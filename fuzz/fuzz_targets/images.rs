#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let payload = STANDARD.encode(data);
    veloxpdf_fuzz::render(&format!("<img src='data:image/png;base64,{payload}'>"));
});
