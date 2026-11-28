use std::{
    collections::VecDeque,
    io::{self, Read},
    path::{Component, Path},
    sync::{Arc, Mutex},
};

use blitz_dom::{BaseDocument, net::Resource};
use blitz_traits::net::{BoxedHandler, Bytes, NetProvider, Request, Url};
use cap_std::{ambient_authority, fs::Dir};

use crate::{Budget, Error, ResourceLimits, Result};

pub(crate) const BASE_URL: &str = "https://veloxpdf.invalid/";

/// Explicit policy for resources referenced by HTML and CSS.
pub trait ResourceLoader: Send + Sync {
    /// Read up to the given byte limit. Return an error for denied resources.
    fn load(&self, url: &Url, max_bytes: usize) -> io::Result<Vec<u8>>;
}

/// Capability-scoped directory for relative HTML and CSS resources.
pub struct DirectoryLoader(Dir);

impl DirectoryLoader {
    /// Open a directory trusted by the application. Requests cannot escape it.
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        Ok(Self(Dir::open_ambient_dir(path, ambient_authority())?))
    }
}

impl ResourceLoader for DirectoryLoader {
    fn load(&self, url: &Url, max_bytes: usize) -> io::Result<Vec<u8>> {
        fn denied() -> io::Error {
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                "resource is outside the allowed origin or directory",
            )
        }

        if !url.as_str().starts_with(BASE_URL) {
            return Err(denied());
        }
        let decoded =
            decode_path(url.path().strip_prefix('/').ok_or_else(denied)?).ok_or_else(denied)?;
        let path = Path::new(&decoded);
        if decoded.contains(['\\', ':', '\0'])
            || path
                .components()
                .any(|component| !matches!(component, Component::Normal(_)))
            || decoded
                .split('/')
                .any(|part| matches!(part, "" | "." | ".."))
        {
            return Err(denied());
        }
        let file = self.0.open(path)?;
        if !file.metadata()?.is_file() {
            return Err(denied());
        }
        read_limited(file, max_bytes)
    }
}

fn decode_path(path: &str) -> Option<String> {
    let mut bytes = path.bytes();
    let mut output = Vec::new();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = (bytes.next()? as char).to_digit(16)?;
            let low = (bytes.next()? as char).to_digit(16)?;
            output.push((high * 16 + low) as u8);
        } else {
            output.push(byte);
        }
    }
    String::from_utf8(output).ok()
}

pub(crate) fn read_limited(input: impl Read, max_bytes: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    input
        .take((max_bytes as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "byte limit exceeded",
        ));
    }
    Ok(bytes)
}

type Pending = (Url, BoxedHandler<Resource>);
const MAX_REQUESTS: usize = 512;

#[derive(Default)]
struct RequestQueue {
    pending: VecDeque<Pending>,
    count: usize,
}

#[derive(Default)]
pub(crate) struct DocumentResources {
    queue: Mutex<RequestQueue>,
    loader: Option<Arc<dyn ResourceLoader>>,
}

impl DocumentResources {
    pub fn new(loader: Option<Arc<dyn ResourceLoader>>) -> Self {
        Self {
            loader,
            ..Self::default()
        }
    }

    pub fn pending(&self) -> bool {
        let queue = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        !queue.pending.is_empty() || queue.count > MAX_REQUESTS
    }

    pub fn resolve(
        &self,
        dom: &mut BaseDocument,
        limits: &ResourceLimits,
        budget: &Budget,
        diagnostics: &mut Vec<String>,
        bytes_loaded: &mut usize,
        image_pixels_loaded: &mut usize,
    ) -> Result<()> {
        let parsed = Arc::new(Mutex::new(None));
        let callback = {
            let parsed = Arc::clone(&parsed);
            Arc::new(move |_, value| {
                *parsed.lock().unwrap_or_else(|e| e.into_inner()) = Some(value)
            })
        };
        let mut count = 0;
        loop {
            let next = {
                let mut queue = self.queue.lock().unwrap_or_else(|e| e.into_inner());
                if queue.count > MAX_REQUESTS {
                    return Err(Error::Limit("resource request count"));
                }
                queue.pending.pop_front()
            };
            let Some((url, handler)) = next else {
                return Ok(());
            };
            budget.check()?;
            count += 1;
            if count > MAX_REQUESTS {
                return Err(Error::Limit("resource request count"));
            }
            let kind = if url.scheme() == "data" {
                format!("embedded resource {}", count)
            } else {
                format!("resource {}", count)
            };
            let available = limits.max_resource_bytes.saturating_sub(*bytes_loaded);
            let bytes = if url.scheme() == "data" {
                decode_data_url(&url, available)
            } else if let Some(loader) = &self.loader {
                loader.load(&url, available).map_err(|e| e.to_string())
            } else {
                Err("no resource loader configured".to_owned())
            };
            let bytes = match bytes {
                Ok(bytes) => bytes,
                Err(error) => {
                    diagnostics.push(format!("{kind}: {error}"));
                    continue;
                }
            };
            if bytes.len() > available {
                return Err(Error::Limit("total resource bytes"));
            }
            *bytes_loaded += bytes.len();
            if let Err(error) = validate_resource(&bytes, limits, image_pixels_loaded) {
                diagnostics.push(format!("{kind}: {error}"));
                continue;
            }
            let bytes = if let Ok(css) = std::str::from_utf8(&bytes)
                && !css
                    .trim_start_matches('\u{feff}')
                    .trim_start()
                    .starts_with('<')
            {
                crate::print_css::pagination_properties(css, false).into_bytes()
            } else {
                bytes
            };
            handler.bytes(dom.id(), Bytes::from(bytes), callback.clone());
            let result = parsed.lock().unwrap_or_else(|e| e.into_inner()).take();
            match result {
                Some(Ok(resource)) => dom.load_resource(resource),
                Some(Err(error)) => diagnostics.push(format!(
                    "{kind}: {}",
                    error.as_deref().unwrap_or("unrecognized resource")
                )),
                None => diagnostics.push(format!("{kind}: resource did not decode")),
            }
        }
    }
}

impl NetProvider<Resource> for DocumentResources {
    fn fetch(&self, _doc_id: usize, request: Request, handler: BoxedHandler<Resource>) {
        let mut queue = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        queue.count = (queue.count + 1).min(MAX_REQUESTS + 1);
        if queue.count <= MAX_REQUESTS {
            queue.pending.push_back((request.url, handler));
        }
    }
}

fn decode_data_url(url: &Url, limit: usize) -> std::result::Result<Vec<u8>, String> {
    let parsed = data_url::DataUrl::process(url.as_str()).map_err(|_| "invalid data URL")?;
    let mut bytes = Vec::new();
    parsed
        .decode(|chunk| {
            if chunk.len() > limit.saturating_sub(bytes.len()) {
                return Err("decoded resource byte limit exceeded");
            }
            bytes.extend_from_slice(chunk);
            Ok(())
        })
        .map_err(|e| format!("{e:?}"))?;
    Ok(bytes)
}

fn validate_resource(bytes: &[u8], limits: &ResourceLimits, pixels: &mut usize) -> Result<()> {
    if let Ok(format) = image::guess_format(bytes) {
        if !matches!(format, image::ImageFormat::Png | image::ImageFormat::Jpeg) {
            return Err(Error::Resource("unsupported image format"));
        }
        let reader = image::ImageReader::with_format(io::Cursor::new(bytes), format);
        let (width, height) = reader
            .into_dimensions()
            .map_err(|_| Error::Resource("invalid image dimensions"))?;
        let count = (width as usize)
            .checked_mul(height as usize)
            .ok_or(Error::Limit("image dimensions"))?;
        if width > 16_384
            || height > 16_384
            || count > limits.max_image_pixels.saturating_sub(*pixels)
        {
            return Err(Error::Limit("total decoded image pixels"));
        }
        *pixels += count;
    } else if bytes.starts_with(b"\0\x01\0\0")
        || bytes.starts_with(b"OTTO")
        || bytes.starts_with(b"ttcf")
    {
        if bytes.len() > limits.max_font_bytes {
            return Err(Error::Limit("font bytes"));
        }
        crate::validate_font(bytes)?;
    } else {
        let text = std::str::from_utf8(bytes)
            .map_err(|_| Error::Resource("unsupported resource format"))?;
        if !text
            .trim_start_matches('\u{feff}')
            .trim_start()
            .starts_with('<')
        {
            crate::print_css::validate_stylesheet(text, limits)?;
        }
    }
    Ok(())
}
