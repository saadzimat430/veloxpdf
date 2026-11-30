#![deny(unsafe_code)]

use std::sync::OnceLock;

use napi::bindgen_prelude::{AsyncTask, Buffer, Either, Env, Error, Result, Status, Task};
use napi_derive::napi;
use veloxpdf::{Margins, Orientation, PageSize, PdfEngine, PdfOptions, ResourceLimits};

#[napi(object)]
pub struct CustomPageSize {
    pub width_mm: f64,
    pub height_mm: f64,
}

#[napi(object)]
pub struct PageMargins {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

#[napi(object)]
pub struct RenderOptions {
    pub page_size: Option<Either<String, CustomPageSize>>,
    pub orientation: Option<String>,
    pub margin_mm: Option<Either<f64, PageMargins>>,
    pub title: Option<String>,
    pub author: Option<String>,
    pub header: Option<String>,
    pub footer: Option<String>,
    pub header_spacing_mm: Option<f64>,
    pub footer_spacing_mm: Option<f64>,
    pub stylesheets: Option<Vec<String>>,
    pub repeat_table_footers: Option<bool>,
    pub compress: Option<bool>,
}

fn invalid(message: impl ToString) -> Error {
    Error::new(Status::InvalidArg, message.to_string())
}

fn pdf_options(options: Option<RenderOptions>) -> Result<PdfOptions> {
    let Some(options) = options else {
        return Ok(PdfOptions::default());
    };
    let mut builder = PdfOptions::builder();
    if let Some(size) = options.page_size {
        builder = builder.page_size(match size {
            Either::A(name) => match name.as_str() {
                "A3" => PageSize::A3,
                "A4" => PageSize::A4,
                "A5" => PageSize::A5,
                "Letter" => PageSize::Letter,
                "Legal" => PageSize::Legal,
                _ => return Err(invalid(format!("Unknown pageSize: {name}"))),
            },
            Either::B(size) => PageSize::Custom {
                width_mm: size.width_mm as f32,
                height_mm: size.height_mm as f32,
            },
        });
    }
    if let Some(orientation) = options.orientation {
        builder = builder.orientation(match orientation.as_str() {
            "portrait" => Orientation::Portrait,
            "landscape" => Orientation::Landscape,
            _ => return Err(invalid(format!("Unknown orientation: {orientation}"))),
        });
    }
    if let Some(margins) = options.margin_mm {
        builder = builder.margins_mm(match margins {
            Either::A(all) => Margins::all(all as f32),
            Either::B(margins) => Margins {
                top: margins.top as f32,
                right: margins.right as f32,
                bottom: margins.bottom as f32,
                left: margins.left as f32,
            },
        });
    }
    if let Some(title) = options.title {
        builder = builder.title(title);
    }
    if let Some(author) = options.author {
        builder = builder.author(author);
    }
    if let Some(header) = options.header {
        builder = builder.header(header);
    }
    if let Some(footer) = options.footer {
        builder = builder.footer(footer);
    }
    if let Some(spacing) = options.header_spacing_mm {
        builder = builder.header_spacing_mm(spacing as f32);
    }
    if let Some(spacing) = options.footer_spacing_mm {
        builder = builder.footer_spacing_mm(spacing as f32);
    }
    if let Some(stylesheets) = options.stylesheets {
        for css in stylesheets {
            builder = builder.stylesheet(css);
        }
    }
    if let Some(repeat) = options.repeat_table_footers {
        builder = builder.repeat_table_footers(repeat);
    }
    if let Some(compress) = options.compress {
        builder = builder.compress(compress);
    }
    builder.build().map_err(invalid)
}

fn render(html: &str, options: &PdfOptions) -> Result<Vec<u8>> {
    static ENGINE: OnceLock<veloxpdf::Result<PdfEngine>> = OnceLock::new();
    let engine = ENGINE
        .get_or_init(PdfEngine::new)
        .as_ref()
        .map_err(|error| Error::from_reason(error.to_string()))?;
    engine
        .render_html(html, options)
        .map_err(|error| Error::from_reason(error.to_string()))
}

pub struct RenderTask {
    html: String,
    options: PdfOptions,
}

impl Task for RenderTask {
    type Output = Vec<u8>;
    type JsValue = Buffer;

    fn compute(&mut self) -> Result<Self::Output> {
        render(&self.html, &self.options)
    }

    fn resolve(&mut self, _: Env, pdf: Self::Output) -> Result<Self::JsValue> {
        Ok(pdf.into())
    }
}

#[napi]
pub fn max_input_bytes() -> u32 {
    ResourceLimits::default().max_input_bytes as u32
}

#[napi]
pub fn render_html(html: String, options: Option<RenderOptions>) -> Result<AsyncTask<RenderTask>> {
    Ok(AsyncTask::new(RenderTask {
        html,
        options: pdf_options(options)?,
    }))
}

#[napi]
pub fn render_html_sync(html: String, options: Option<RenderOptions>) -> Result<Buffer> {
    render(&html, &pdf_options(options)?).map(Buffer::from)
}
