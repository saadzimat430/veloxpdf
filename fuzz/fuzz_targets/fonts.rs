#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = veloxpdf::PdfEngine::builder()
        .system_fonts(false)
        .register_font(data.to_vec())
        .build();
});
