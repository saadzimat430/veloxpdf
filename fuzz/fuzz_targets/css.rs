#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let stylesheet = String::from_utf8_lossy(data).replace('<', "\\3c ");
    veloxpdf_fuzz::render(&format!(
        "<style>{stylesheet}</style><section><p class=a>Text</p></section>"
    ));
});
