# VeloxPDF

VeloxPDF renders HTML and print CSS into paginated vector PDFs with selectable
text. It runs headlessly and loads resources offline by default.

Install with `cargo add veloxpdf`. The minimum supported Rust version is 1.100.

```rust
use veloxpdf::{PageSize, PdfEngine, PdfOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = PdfEngine::new()?;
    let options = PdfOptions::builder()
        .page_size(PageSize::A4)
        .margin_mm(20.0)
        .build()?;
    let pdf = engine.render_html("<h1>Hello, PDF</h1>", &options)?;
    std::fs::write("hello.pdf", pdf)?;
    Ok(())
}
```

Reuse a `PdfEngine` across requests. Use `DirectoryLoader` to grant access to
local assets under a specific directory.

[API documentation](https://docs.rs/veloxpdf) ·
[CSS support](https://github.com/saadzimat430/veloxpdf/blob/main/CSS_SUPPORT.md) ·
[Source repository](https://github.com/saadzimat430/veloxpdf)
