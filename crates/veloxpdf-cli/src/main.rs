#![forbid(unsafe_code)]

use std::error::Error;
use std::fs::File;
use std::io::{self, Read, Write};
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use clap::{Args, Parser, ValueEnum};
use veloxpdf::{
    DirectoryLoader, Margins, Orientation, PageSize, PdfEngine, PdfOptions, ResourceLimits,
};

#[derive(Parser)]
#[command(name = "veloxpdf", version, about = "Render an HTML document as a PDF")]
struct Cli {
    /// HTML file or '-' to read UTF-8 HTML from standard input.
    input: PathBuf,

    /// PDF file or '-' to write PDF bytes to standard output.
    #[arg(short, long, default_value = "-")]
    output: PathBuf,

    /// A3, A4, A5, Letter, Legal, or custom WIDTHxHEIGHT (e.g. 210x297mm).
    #[arg(long, value_parser = parse_page_size)]
    page_size: Option<PageSize>,

    /// Orientation of the output page.
    #[arg(long, value_enum)]
    orientation: Option<CliOrientation>,

    /// Set every page margin. Bare numbers are in millimeters.
    #[arg(long, value_parser = parse_length)]
    margin: Option<f32>,

    /// Override the top page margin.
    #[arg(long, value_parser = parse_length)]
    margin_top: Option<f32>,

    /// Override the right page margin.
    #[arg(long, value_parser = parse_length)]
    margin_right: Option<f32>,

    /// Override the bottom page margin.
    #[arg(long, value_parser = parse_length)]
    margin_bottom: Option<f32>,

    /// Override the left page margin.
    #[arg(long, value_parser = parse_length)]
    margin_left: Option<f32>,

    /// Register a local font file. May be repeated.
    #[arg(long, value_name = "FILE")]
    font: Vec<PathBuf>,

    /// Use only the built-in font and any explicitly registered fonts.
    #[arg(long)]
    no_system_fonts: bool,

    /// Add a local UTF-8 stylesheet. May be repeated.
    #[arg(long, value_name = "FILE")]
    stylesheet: Vec<PathBuf>,

    /// Allow document resources under this directory.
    #[arg(long, value_name = "DIR")]
    base_dir: Option<PathBuf>,

    /// Header text. Use {page} and {pages} for page numbers.
    #[arg(long)]
    header: Option<String>,

    /// Footer text. Use {page} and {pages} for page numbers.
    #[arg(long)]
    footer: Option<String>,

    /// Spacing between the header baseline and the top of the content area.
    #[arg(long, value_parser = parse_length)]
    header_spacing: Option<f32>,

    /// Additional spacing between the bottom of the content area and the footer.
    #[arg(long, value_parser = parse_length)]
    footer_spacing: Option<f32>,

    /// Repeat table footers when tables continue onto another page.
    #[arg(long)]
    repeat_table_footers: bool,

    /// Disable PDF stream compression.
    #[arg(long)]
    uncompressed: bool,

    /// PDF document title.
    #[arg(long)]
    title: Option<String>,

    /// PDF document author.
    #[arg(long)]
    author: Option<String>,

    /// Treat rendering diagnostics as errors before writing the PDF.
    #[arg(long)]
    strict: bool,

    /// Print rendering diagnostics to standard error.
    #[arg(short, long)]
    verbose: bool,

    #[command(flatten)]
    limits: LimitArgs,
}

#[derive(Clone, Copy, ValueEnum)]
enum CliOrientation {
    Portrait,
    Landscape,
}

impl From<CliOrientation> for Orientation {
    fn from(value: CliOrientation) -> Self {
        match value {
            CliOrientation::Portrait => Self::Portrait,
            CliOrientation::Landscape => Self::Landscape,
        }
    }
}

#[derive(Args)]
#[command(next_help_heading = "Resource limits")]
struct LimitArgs {
    /// Maximum bytes of HTML.
    #[arg(long)]
    max_input_bytes: Option<NonZeroUsize>,

    /// Maximum DOM node count.
    #[arg(long)]
    max_nodes: Option<NonZeroUsize>,

    /// Maximum DOM nesting depth.
    #[arg(long)]
    max_depth: Option<NonZeroUsize>,

    /// Maximum stylesheet bytes.
    #[arg(long)]
    max_stylesheet_bytes: Option<NonZeroUsize>,

    /// Maximum total bytes of loaded document resources.
    #[arg(long)]
    max_resource_bytes: Option<NonZeroUsize>,

    /// Maximum total decoded image pixels.
    #[arg(long)]
    max_image_pixels: Option<NonZeroUsize>,

    /// Maximum bytes per font.
    #[arg(long)]
    max_font_bytes: Option<NonZeroUsize>,

    /// Maximum PDF page count.
    #[arg(long)]
    max_pages: Option<NonZeroUsize>,

    /// Maximum number of layout nodes.
    #[arg(long)]
    max_layout_nodes: Option<NonZeroUsize>,

    /// Cooperative rendering deadline in milliseconds.
    #[arg(long, value_name = "MS")]
    timeout_ms: Option<NonZeroU64>,
}

impl From<LimitArgs> for ResourceLimits {
    fn from(args: LimitArgs) -> Self {
        let defaults = Self::default();
        Self {
            max_input_bytes: args
                .max_input_bytes
                .map_or(defaults.max_input_bytes, NonZeroUsize::get),
            max_nodes: args.max_nodes.map_or(defaults.max_nodes, NonZeroUsize::get),
            max_depth: args.max_depth.map_or(defaults.max_depth, NonZeroUsize::get),
            max_stylesheet_bytes: args
                .max_stylesheet_bytes
                .map_or(defaults.max_stylesheet_bytes, NonZeroUsize::get),
            max_resource_bytes: args
                .max_resource_bytes
                .map_or(defaults.max_resource_bytes, NonZeroUsize::get),
            max_image_pixels: args
                .max_image_pixels
                .map_or(defaults.max_image_pixels, NonZeroUsize::get),
            max_font_bytes: args
                .max_font_bytes
                .map_or(defaults.max_font_bytes, NonZeroUsize::get),
            max_pages: args.max_pages.map_or(defaults.max_pages, NonZeroUsize::get),
            max_layout_nodes: args
                .max_layout_nodes
                .map_or(defaults.max_layout_nodes, NonZeroUsize::get),
            timeout: args
                .timeout_ms
                .map_or(defaults.timeout, |ms| Some(Duration::from_millis(ms.get()))),
        }
    }
}

fn parse_length(input: &str) -> Result<f32, String> {
    let input = input.trim().to_ascii_lowercase();
    let (number, factor) = [
        ("mm", 1.0),
        ("cm", 10.0),
        ("in", 25.4),
        ("pt", 25.4 / 72.0),
        ("px", 25.4 / 96.0),
    ]
    .into_iter()
    .find_map(|(suffix, factor)| input.strip_suffix(suffix).map(|prefix| (prefix, factor)))
    .unwrap_or((input.as_str(), 1.0));
    let millimeters = number
        .trim()
        .parse::<f32>()
        .map_err(|_| format!("invalid physical length '{input}'"))?
        * factor;
    if !millimeters.is_finite() || millimeters < 0.0 {
        return Err(format!(
            "length must be finite and nonnegative, got '{input}'"
        ));
    }
    Ok(millimeters)
}

fn parse_page_size(input: &str) -> Result<PageSize, String> {
    let normalized = input.trim().to_ascii_lowercase();
    let size = match normalized.as_str() {
        "a3" => PageSize::A3,
        "a4" => PageSize::A4,
        "a5" => PageSize::A5,
        "letter" => PageSize::Letter,
        "legal" => PageSize::Legal,
        value => {
            let (separator, _) = value
                .match_indices('x')
                .find(|(index, _)| {
                    value[index + 1..]
                        .trim_start()
                        .starts_with(|character: char| {
                            character.is_ascii_digit() || matches!(character, '.' | '+' | '-')
                        })
                })
                .ok_or_else(|| format!("unknown page size '{input}'"))?;
            let width = value[..separator].trim();
            let height = value[separator + 1..].trim();
            let shared_unit = ["mm", "cm", "in", "pt", "px"]
                .into_iter()
                .find(|suffix| height.ends_with(suffix))
                .unwrap_or_default();
            let width_mm = if width.ends_with(|c: char| c.is_ascii_alphabetic()) {
                parse_length(width)?
            } else {
                parse_length(&format!("{width}{shared_unit}"))?
            };
            let height_mm = parse_length(height)?;
            if width_mm <= 0.0 || height_mm <= 0.0 {
                return Err("custom dimensions must be greater than zero".to_owned());
            }
            PageSize::Custom {
                width_mm,
                height_mm,
            }
        }
    };
    Ok(size)
}

fn read_bounded(reader: impl Read, limit: usize, source: &str) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let read_limit = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    reader.take(read_limit).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{source} exceeds the {limit}-byte limit"),
        ));
    }
    Ok(bytes)
}

fn read_file(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let source = path.display().to_string();
    let result = File::open(path).and_then(|file| read_bounded(file, limit, &source));
    result
        .map_err(|error| io::Error::new(error.kind(), format!("could not read {source}: {error}")))
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let limits = ResourceLimits::from(cli.limits);
    let input = if cli.input == Path::new("-") {
        read_bounded(io::stdin().lock(), limits.max_input_bytes, "standard input")?
    } else {
        read_file(&cli.input, limits.max_input_bytes)?
    };
    let html = String::from_utf8(input)?;
    let mut engine = PdfEngine::builder()
        .limits(limits.clone())
        .system_fonts(!cli.no_system_fonts);
    if let Some(directory) = cli.base_dir {
        engine = engine.resource_loader(Arc::new(DirectoryLoader::new(directory)?));
    }
    let mut remaining_font_bytes = limits.max_resource_bytes;
    for font in cli.font {
        let bytes = read_file(&font, limits.max_font_bytes.min(remaining_font_bytes))?;
        remaining_font_bytes -= bytes.len();
        engine = engine.register_font(bytes);
    }
    let engine = engine.build()?;
    let mut options = PdfOptions::builder()
        .repeat_table_footers(cli.repeat_table_footers)
        .compress(!cli.uncompressed);
    if let Some(page_size) = cli.page_size {
        options = options.page_size(page_size);
    }
    if let Some(orientation) = cli.orientation {
        options = options.orientation(orientation.into());
    }
    if [
        cli.margin,
        cli.margin_top,
        cli.margin_right,
        cli.margin_bottom,
        cli.margin_left,
    ]
    .into_iter()
    .any(|value| value.is_some())
    {
        let all = cli.margin.unwrap_or(15.0);
        options = options.margins_mm(Margins {
            top: cli.margin_top.unwrap_or(all),
            right: cli.margin_right.unwrap_or(all),
            bottom: cli.margin_bottom.unwrap_or(all),
            left: cli.margin_left.unwrap_or(all),
        });
    }
    if let Some(title) = cli.title {
        options = options.title(title);
    }
    if let Some(author) = cli.author {
        options = options.author(author);
    }
    if let Some(header) = cli.header {
        options = options.header(header);
    }
    if let Some(footer) = cli.footer {
        options = options.footer(footer);
    }
    if let Some(spacing) = cli.header_spacing {
        options = options.header_spacing_mm(spacing);
    }
    if let Some(spacing) = cli.footer_spacing {
        options = options.footer_spacing_mm(spacing);
    }
    let mut remaining_css_bytes = limits.max_stylesheet_bytes;
    for path in cli.stylesheet {
        let css = read_file(&path, remaining_css_bytes)?;
        remaining_css_bytes -= css.len();
        options = options.stylesheet(String::from_utf8(css)?);
    }
    let output = engine.render_html_with_diagnostics(&html, &options.build()?)?;
    if cli.verbose || cli.strict {
        for diagnostic in &output.diagnostics {
            eprintln!("veloxpdf: {diagnostic}");
        }
    }
    if cli.strict && !output.diagnostics.is_empty() {
        return Err("strict mode rejected rendering diagnostics".into());
    }
    if cli.output == Path::new("-") {
        let mut stdout = io::stdout().lock();
        stdout.write_all(&output.pdf)?;
        stdout.flush()?;
    } else {
        std::fs::write(&cli.output, output.pdf).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("could not write {}: {error}", cli.output.display()),
            )
        })?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("veloxpdf: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_physical_dimensions() {
        assert!((parse_length("72pt").unwrap() - 25.4).abs() < 0.001);
        assert!((parse_length("96px").unwrap() - 25.4).abs() < 0.001);
        assert!(parse_length("NaN").is_err());
        assert!(parse_length("-1mm").is_err());
        let PageSize::Custom {
            width_mm,
            height_mm,
        } = parse_page_size("8.5x11in").unwrap()
        else {
            panic!("expected a custom paper size");
        };
        assert!((width_mm - 215.9).abs() < 0.001);
        assert!((height_mm - 279.4).abs() < 0.001);
        let (width_mm, height_mm) = parse_page_size("96px x 192px").unwrap().dimensions_mm();
        assert!((width_mm - 25.4).abs() < 0.001);
        assert!((height_mm - 50.8).abs() < 0.001);
        assert!(parse_page_size("0x10mm").is_err());
    }

    #[test]
    fn caps_input_before_reading_the_entire_stream() {
        assert_eq!(read_bounded(&b"123"[..], 3, "test").unwrap(), b"123");
        let err = read_bounded(&b"1234"[..], 3, "test").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }
}
