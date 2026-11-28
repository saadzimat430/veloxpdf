use veloxpdf::{PageSize, PdfEngine, PdfOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = PdfEngine::new()?;
    let options = PdfOptions::builder()
        .page_size(PageSize::A4)
        .margin_mm(20.0)
        .build()?;
    let pdf = engine.render_html("<h1>Hello, PDF</h1><p>Rendered by veloxpdf.</p>", &options)?;
    std::fs::write("hello.pdf", pdf)?;
    Ok(())
}
