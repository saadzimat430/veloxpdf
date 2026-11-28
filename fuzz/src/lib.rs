use std::{sync::LazyLock, time::Duration};

use veloxpdf::{PdfEngine, PdfOptions, ResourceLimits};

static ENGINE: LazyLock<PdfEngine> = LazyLock::new(|| {
    let limits = ResourceLimits {
        max_input_bytes: 128 * 1024,
        max_nodes: 4096,
        max_depth: 48,
        max_pages: 12,
        max_image_pixels: 262_144,
        max_font_bytes: 128 * 1024,
        max_resource_bytes: 128 * 1024,
        max_layout_nodes: 8192,
        timeout: Some(Duration::from_secs(1)),
        ..ResourceLimits::default()
    };
    PdfEngine::builder()
        .system_fonts(false)
        .limits(limits)
        .build()
        .expect("valid fuzz engine")
});

pub fn render(html: &str) {
    if let Ok(bytes) = ENGINE.render_html(html, &PdfOptions::default()) {
        assert!(bytes.starts_with(b"%PDF-"));
    }
}
