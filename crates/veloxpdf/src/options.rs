//! Page settings and resource budgets.

use crate::{Error, Result};

pub(crate) const PX_PER_MM: f32 = 96.0 / 25.4;
pub(crate) const PT_PER_PX: f32 = 0.75;

/// Physical dimensions before applying orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum PageSize {
    A3,
    #[default]
    A4,
    A5,
    Letter,
    Legal,
    Custom {
        width_mm: f32,
        height_mm: f32,
    },
}

impl PageSize {
    /// Physical dimensions in millimetres.
    pub fn dimensions_mm(self) -> (f32, f32) {
        match self {
            Self::A3 => (297.0, 420.0),
            Self::A4 => (210.0, 297.0),
            Self::A5 => (148.0, 210.0),
            Self::Letter => (215.9, 279.4),
            Self::Legal => (215.9, 355.6),
            Self::Custom {
                width_mm,
                height_mm,
            } => (width_mm, height_mm),
        }
    }
}

/// Page orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Portrait,
    Landscape,
}

/// Page margin sizes in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Margins {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Margins {
    /// Set all four margins to the same physical size.
    pub const fn all(mm: f32) -> Self {
        Self {
            top: mm,
            right: mm,
            bottom: mm,
            left: mm,
        }
    }
}

/// Validated per-render document options.
#[derive(Clone, Debug)]
pub struct PdfOptions {
    pub(crate) page_size: Option<PageSize>,
    pub(crate) orientation: Option<Orientation>,
    pub(crate) margins: Option<Margins>,
    pub(crate) title: Option<String>,
    pub(crate) author: Option<String>,
    pub(crate) header: Option<String>,
    pub(crate) footer: Option<String>,
    pub(crate) header_spacing_mm: f32,
    pub(crate) footer_spacing_mm: f32,
    pub(crate) stylesheets: Vec<String>,
    pub(crate) repeat_table_footers: bool,
    pub(crate) compress: bool,
}

impl Default for PdfOptions {
    fn default() -> Self {
        Self {
            page_size: None,
            orientation: None,
            margins: None,
            title: None,
            author: None,
            header: None,
            footer: None,
            stylesheets: Vec::new(),
            header_spacing_mm: 3.0,
            footer_spacing_mm: 3.0,
            repeat_table_footers: false,
            compress: true,
        }
    }
}

impl PdfOptions {
    /// Start from A4 portrait with 15 mm margins. CSS can override unset settings.
    pub fn builder() -> PdfOptionsBuilder {
        PdfOptionsBuilder(Self::default())
    }
}

/// Builder for per-render options.
#[derive(Clone, Debug, Default)]
pub struct PdfOptionsBuilder(PdfOptions);

impl PdfOptionsBuilder {
    pub fn page_size(mut self, size: PageSize) -> Self {
        self.0.page_size = Some(size);
        self
    }
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.0.orientation = Some(orientation);
        self
    }
    pub fn margin_mm(self, mm: f32) -> Self {
        self.margins_mm(Margins::all(mm))
    }
    pub fn margins_mm(mut self, margins: Margins) -> Self {
        self.0.margins = Some(margins);
        self
    }
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.0.title = Some(title.into());
        self
    }
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.0.author = Some(author.into());
        self
    }
    /// Plain text printed above every content fragment. Supports {page} and {pages}.
    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.0.header = Some(header.into());
        self
    }
    /// Plain text printed below every content fragment. Supports {page} and {pages}.
    pub fn footer(mut self, footer: impl Into<String>) -> Self {
        self.0.footer = Some(footer.into());
        self
    }
    pub fn header_spacing_mm(mut self, mm: f32) -> Self {
        self.0.header_spacing_mm = mm;
        self
    }
    pub fn footer_spacing_mm(mut self, mm: f32) -> Self {
        self.0.footer_spacing_mm = mm;
        self
    }
    /// Append a stylesheet at author origin.
    pub fn stylesheet(mut self, css: impl Into<String>) -> Self {
        self.0.stylesheets.push(css.into());
        self
    }
    pub fn repeat_table_footers(mut self, repeat: bool) -> Self {
        self.0.repeat_table_footers = repeat;
        self
    }
    pub fn compress(mut self, compress: bool) -> Self {
        self.0.compress = compress;
        self
    }
    pub fn build(self) -> Result<PdfOptions> {
        let opts = self.0;
        Geometry::new(&opts, PrintSettings::default())?;
        for value in [opts.header_spacing_mm, opts.footer_spacing_mm] {
            if !value.is_finite() || !(0.0..=1000.0).contains(&value) {
                return Err(Error::Options(
                    "header and footer spacing must be finite and between 0 and 1000 mm",
                ));
            }
        }
        Ok(opts)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PrintSettings {
    pub size: Option<PageSize>,
    pub orientation: Option<Orientation>,
    pub margins: Option<Margins>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Geometry {
    pub width: f32,
    pub height: f32,
    pub left: f32,
    pub top: f32,
    pub content_width: f32,
    pub content_height: f32,
}

impl Geometry {
    pub fn new(opts: &PdfOptions, css: PrintSettings) -> Result<Self> {
        let (mut width, mut height) = opts
            .page_size
            .or(css.size)
            .unwrap_or_default()
            .dimensions_mm();
        match opts.orientation.or(css.orientation) {
            Some(Orientation::Landscape) if width < height => {
                std::mem::swap(&mut width, &mut height)
            }
            Some(Orientation::Portrait) if width > height => {
                std::mem::swap(&mut width, &mut height)
            }
            _ => (),
        }
        let Margins {
            top,
            right,
            bottom,
            left,
        } = opts.margins.or(css.margins).unwrap_or(Margins::all(15.0));
        if [width, height]
            .into_iter()
            .any(|n| !n.is_finite() || !(1.0..=2000.0).contains(&n))
            || [top, right, bottom, left]
                .into_iter()
                .any(|n| !n.is_finite() || n < 0.0)
            || width - left - right < 1.0
            || height - top - bottom < 1.0
        {
            return Err(Error::Options(
                "page dimensions and margins must leave at least 1 mm of content in both directions",
            ));
        }
        Ok(Self {
            width: width * PX_PER_MM,
            height: height * PX_PER_MM,
            left: left * PX_PER_MM,
            top: top * PX_PER_MM,
            content_width: (width - left - right) * PX_PER_MM,
            content_height: (height - top - bottom) * PX_PER_MM,
        })
    }
}
