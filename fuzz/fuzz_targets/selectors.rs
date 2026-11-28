#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let selector = String::from_utf8_lossy(data).replace('<', "\\3c ");
    veloxpdf_fuzz::render(&format!(
        "<style>{selector} {{ display:grid; color:red; }}</style><div><p class=entry>Text</p></div>"
    ));
});
