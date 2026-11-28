//! Headless HTML and CSS rendering into paginated vector PDFs.
#![forbid(unsafe_code)]

mod display;
mod options;
mod pagination;
mod print_css;
mod resources;

use std::{
    fs::File,
    io::{self, Write},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use blitz_dom::{BaseDocument, DocumentConfig, local_name};
use blitz_html::DocumentHtmlParser;
use blitz_traits::shell::{ColorScheme, Viewport};
use parley::{FontContext, fontique::Blob};

use options::{Geometry, PrintSettings};
use resources::{BASE_URL, DocumentResources, read_limited};

pub use blitz_traits::net::Url;
pub use options::{Margins, Orientation, PageSize, PdfOptions, PdfOptionsBuilder};
pub use resources::{DirectoryLoader, ResourceLoader};

/// Errors returned by the renderer and public I/O helpers.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid PDF options: {0}")]
    Options(&'static str),
    #[error("resource budget exceeded: {0}")]
    Limit(&'static str),
    #[error("resource rejected: {0}")]
    Resource(&'static str),
    #[error("rendering was cancelled")]
    Cancelled,
    #[error("rendering timed out")]
    Timeout,
    #[error("PDF serialization failed: {0}")]
    Pdf(String),
    #[error("input is not UTF-8")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Work and allocation limits applied independently to each document.
#[derive(Clone, Debug)]
pub struct ResourceLimits {
    pub max_input_bytes: usize,
    pub max_nodes: usize,
    pub max_depth: usize,
    pub max_stylesheet_bytes: usize,
    pub max_resource_bytes: usize,
    pub max_image_pixels: usize,
    pub max_font_bytes: usize,
    pub max_pages: usize,
    pub max_layout_nodes: usize,
    pub timeout: Option<Duration>,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 4 * 1024 * 1024,
            max_nodes: 70_000,
            max_depth: 128,
            max_stylesheet_bytes: 256 * 1024,
            max_resource_bytes: 32 * 1024 * 1024,
            max_image_pixels: 16 * 1024 * 1024,
            max_font_bytes: 16 * 1024 * 1024,
            max_pages: 512,
            max_layout_nodes: 100_000,
            timeout: Some(Duration::from_secs(30)),
        }
    }
}

/// Shared cancellation flag used at rendering phase boundaries.
#[derive(Clone, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub(crate) struct Budget<'a> {
    token: Option<&'a CancellationToken>,
    start: Instant,
    timeout: Option<Duration>,
}

impl Budget<'_> {
    fn check(&self) -> Result<()> {
        if self
            .token
            .is_some_and(|token| token.0.load(Ordering::Relaxed))
        {
            return Err(Error::Cancelled);
        }
        if self
            .timeout
            .is_some_and(|timeout| self.start.elapsed() >= timeout)
        {
            return Err(Error::Timeout);
        }
        Ok(())
    }
}

/// A render result with recoverable resource and rendering diagnostics.
#[derive(Debug)]
pub struct RenderOutput {
    pub pdf: Vec<u8>,
    pub diagnostics: Vec<String>,
}

/// Reusable renderer. Each render owns its document, layout and PDF state.
pub struct PdfEngine {
    fonts: Mutex<FontContext>,
    loader: Option<Arc<dyn ResourceLoader>>,
    limits: ResourceLimits,
}

impl std::fmt::Debug for PdfEngine {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PdfEngine")
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

/// Configures fonts and document resource policy before creating an engine.
#[derive(Default)]
pub struct PdfEngineBuilder {
    fonts: Vec<Vec<u8>>,
    loader: Option<Arc<dyn ResourceLoader>>,
    limits: ResourceLimits,
    disable_system_fonts: bool,
}

impl PdfEngineBuilder {
    /// Register a TrueType or OpenType font or collection.
    pub fn register_font(mut self, data: Vec<u8>) -> Self {
        self.fonts.push(data);
        self
    }

    pub fn resource_loader(mut self, loader: Arc<dyn ResourceLoader>) -> Self {
        self.loader = Some(loader);
        self
    }

    pub fn limits(mut self, limits: ResourceLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Limit font discovery to the built-in family and registered faces.
    pub fn system_fonts(mut self, enabled: bool) -> Self {
        self.disable_system_fonts = !enabled;
        self
    }

    pub fn build(self) -> Result<PdfEngine> {
        let mut font_context = if self.disable_system_fonts {
            FontContext {
                collection: parley::fontique::Collection::new(
                    parley::fontique::CollectionOptions {
                        system_fonts: false,
                        shared: false,
                    },
                ),
                ..FontContext::default()
            }
        } else {
            FontContext::new()
        };
        let fonts = builtin_font();
        let builtin_families = font_context
            .collection
            .register_fonts(Blob::new(Arc::new(fonts)), None);
        for face in [
            &include_bytes!("../assets/NotoSans-Bold.ttf")[..],
            &include_bytes!("../assets/NotoSans-Italic.ttf")[..],
            &include_bytes!("../assets/NotoSans-BoldItalic.ttf")[..],
        ] {
            font_context
                .collection
                .register_fonts(Blob::new(Arc::new(face)), None);
        }
        if self.disable_system_fonts {
            use parley::fontique::GenericFamily;
            for generic in [
                GenericFamily::Serif,
                GenericFamily::SansSerif,
                GenericFamily::Monospace,
            ] {
                font_context
                    .collection
                    .set_generic_families(generic, builtin_families.iter().map(|(id, _)| *id));
            }
        }
        let mut total = 0usize;
        for font in self.fonts {
            total = total.saturating_add(font.len());
            if font.len() > self.limits.max_font_bytes || total > self.limits.max_resource_bytes {
                return Err(Error::Limit("registered font bytes"));
            }
            validate_font(&font)?;
            if font_context
                .collection
                .register_fonts(Blob::new(Arc::new(font)), None)
                .is_empty()
            {
                return Err(Error::Resource("font has no usable faces"));
            }
        }
        Ok(PdfEngine {
            fonts: Mutex::new(font_context),
            loader: self.loader,
            limits: self.limits,
        })
    }
}

fn builtin_font() -> &'static [u8] {
    include_bytes!("../assets/NotoSans.ttf")
}

pub(crate) fn validate_font(data: &[u8]) -> Result<()> {
    let count = ttf_parser::fonts_in_collection(data).unwrap_or(1);
    if count == 0 || count > 64 {
        return Err(Error::Resource("invalid font or too many faces"));
    }
    for index in 0..count {
        let face = ttf_parser::Face::parse(data, index)
            .map_err(|_| Error::Resource("invalid OpenType font"))?;
        if face.permissions() == Some(ttf_parser::Permissions::Restricted)
            || !face.is_subsetting_allowed()
            || !face.is_outline_embedding_allowed()
        {
            return Err(Error::Resource(
                "font permissions prohibit embedded subsets",
            ));
        }
    }
    Ok(())
}

impl PdfEngine {
    pub fn new() -> Result<Self> {
        Self::builder().build()
    }

    pub fn builder() -> PdfEngineBuilder {
        PdfEngineBuilder::default()
    }

    pub fn render_html(&self, html: &str, options: &PdfOptions) -> Result<Vec<u8>> {
        Ok(self.render_html_with_diagnostics(html, options)?.pdf)
    }

    pub fn render_html_file(
        &self,
        path: impl AsRef<Path>,
        options: &PdfOptions,
    ) -> Result<Vec<u8>> {
        let bytes = read_limited(File::open(path)?, self.limits.max_input_bytes)?;
        self.render_html(&String::from_utf8(bytes)?, options)
    }

    pub fn render_html_to(
        &self,
        html: &str,
        options: &PdfOptions,
        mut output: impl Write,
    ) -> Result<()> {
        output.write_all(&self.render_html(html, options)?)?;
        Ok(())
    }

    pub fn render_html_with_diagnostics(
        &self,
        html: &str,
        options: &PdfOptions,
    ) -> Result<RenderOutput> {
        self.render_html_cancellable(html, options, None)
    }

    pub fn render_html_cancellable(
        &self,
        html: &str,
        options: &PdfOptions,
        token: Option<&CancellationToken>,
    ) -> Result<RenderOutput> {
        let budget = Budget {
            token,
            start: Instant::now(),
            timeout: self.limits.timeout,
        };
        budget.check()?;
        if html.len() > self.limits.max_input_bytes {
            return Err(Error::Limit("HTML input bytes"));
        }

        if options
            .stylesheets
            .iter()
            .try_fold(0usize, |sum, sheet| sum.checked_add(sheet.len()))
            .is_none_or(|bytes| bytes > self.limits.max_stylesheet_bytes)
        {
            return Err(Error::Limit("configured stylesheet bytes"));
        }
        let fonts = self.fonts.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let provider = Arc::new(DocumentResources::new(self.loader.clone()));
        let mut diagnostics = Vec::new();
        let mut bytes_loaded = 0;
        let mut image_pixels_loaded = 0;
        let mut doc = BaseDocument::new(DocumentConfig {
            base_url: Some(BASE_URL.to_owned()),
            ua_stylesheets: Some(vec![
                blitz_dom::DEFAULT_CSS.to_owned(),
                PRINT_DEFAULTS.to_owned(),
            ]),
            net_provider: Some(provider.clone()),
            font_ctx: Some(fonts),
            ..DocumentConfig::default()
        });
        doc.defer_author_styles(true);
        {
            use html5ever::tendril::TendrilSink;
            let mut edit = doc.mutate();
            let sink = DocumentHtmlParser::new(&mut edit);
            html5ever::parse_document(
                sink,
                html5ever::ParseOpts {
                    tree_builder: html5ever::tree_builder::TreeBuilderOpts {
                        scripting_enabled: false,
                        iframe_srcdoc: false,
                        drop_doctype: true,
                        ..Default::default()
                    },
                    ..Default::default()
                },
            )
            .one(html);
        }
        doc.defer_author_styles(false);
        budget.check()?;
        let mut print = inspect_document(&mut doc, &self.limits)?;
        append_stylesheets(&mut doc, options, &self.limits, &mut print)?;
        let geometry = Geometry::new(options, print)?;
        doc.set_viewport(Viewport::new(
            geometry.content_width.floor() as u32,
            geometry.content_height.floor() as u32,
            1.0,
            ColorScheme::Light,
        ));
        doc.set_print_media();

        for _ in 0..8 {
            provider.resolve(
                &mut doc,
                &self.limits,
                &budget,
                &mut diagnostics,
                &mut bytes_loaded,
                &mut image_pixels_loaded,
            )?;
            doc.resolve(0.0);
            budget.check()?;
            if doc.tree().len() > self.limits.max_layout_nodes {
                return Err(Error::Limit("layout nodes"));
            }
            if doc.table_limits_exceeded() {
                return Err(Error::Limit("table occupancy"));
            }
            if !provider.pending() {
                let fragments =
                    pagination::paginate(&doc, geometry, options, &self.limits, &budget)?;
                let pdf = display::render(
                    &doc,
                    geometry,
                    options,
                    &fragments,
                    &budget,
                    &mut diagnostics,
                )?;
                return Ok(RenderOutput { pdf, diagnostics });
            }
        }
        Err(Error::Limit("resource layout rounds"))
    }
}

const PRINT_DEFAULTS: &str = "
    html, body { margin: 0; font-family: 'Noto Sans', sans-serif; }
    img, svg { max-width: 100%; }
    script, noscript > script, template { display: none; }
    *, *::before, *::after {
        --veloxpdf-break-before: initial;
        --veloxpdf-break-after: initial;
        --veloxpdf-break-inside: initial;
    }

";

fn inspect_document(doc: &mut BaseDocument, limits: &ResourceLimits) -> Result<PrintSettings> {
    if doc.tree().len() > limits.max_nodes {
        return Err(Error::Limit("DOM nodes"));
    }
    let mut print = PrintSettings::default();
    let mut style_elements = Vec::new();
    let mut inline_styles = Vec::new();
    let mut pending = vec![(doc.root_node().id, 0)];
    while let Some((id, depth)) = pending.pop() {
        if depth > limits.max_depth.min(192) {
            return Err(Error::Limit("DOM depth"));
        }
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        if node.data.is_element_with_tag_name(&local_name!("style")) {
            let stylesheet = node.text_content();
            print_css::validate_stylesheet(&stylesheet, limits)?;
            let media = node.attr(local_name!("media")).unwrap_or_default().trim();
            let css = print_css::pagination_properties(&stylesheet, false);
            let css = match media {
                "" => css,
                "print" | "all" => css,
                _ => {
                    print_css::validate_stylesheet(media, limits)?;
                    // The media attribute is a condition, not a source of rules.
                    if media.contains(['{', '}', ';', '@']) {
                        continue;
                    }
                    format!("@media {media} {{ {css} }}")
                }
            };
            print_css::page_rules(&css, &mut print);
            style_elements.push((id, css));
        }
        if let Some(css) = node.attr(local_name!("style")) {
            print_css::validate_stylesheet(css, limits)?;
            inline_styles.push((id, print_css::pagination_properties(css, true)));
        }
        pending.extend(node.children.iter().rev().map(|&child| (child, depth + 1)));
    }
    for (id, css) in style_elements {
        let sheet = doc.make_stylesheet(css, style::stylesheets::Origin::Author);
        doc.add_stylesheet_for_node(sheet, id);
    }
    let mut edit = doc.mutate();
    for (id, css) in inline_styles {
        edit.set_attribute(id, blitz_dom::qual_name!("style", html), &css);
    }
    Ok(print)
}

fn append_stylesheets(
    doc: &mut BaseDocument,
    options: &PdfOptions,
    limits: &ResourceLimits,
    settings: &mut PrintSettings,
) -> Result<()> {
    let head = doc
        .root_element()
        .children
        .iter()
        .copied()
        .find(|id| {
            doc.get_node(*id)
                .is_some_and(|node| node.data.is_element_with_tag_name(&local_name!("head")))
        })
        .ok_or(Error::Resource("HTML parser did not create a head"))?;
    for stylesheet in &options.stylesheets {
        print_css::validate_stylesheet(stylesheet, limits)?;
        print_css::page_rules(stylesheet, settings);
        let element = doc.create_node(blitz_dom::NodeData::Element(blitz_dom::ElementData::new(
            blitz_dom::qual_name!("style", html),
            Vec::new(),
        )));
        let text = doc.create_text_node(&print_css::pagination_properties(stylesheet, false));
        let mut edit = doc.mutate();
        edit.append_children(element, &[text]);
        edit.append_children(head, &[element]);
    }
    Ok(())
}
