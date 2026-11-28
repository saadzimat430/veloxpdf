#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use rustpdf_native::{
        RustPdfBuffer, rustpdf_buffer_free, rustpdf_engine_create, rustpdf_engine_destroy,
        rustpdf_render_html,
    };
    use std::ptr;

    let mut engine = ptr::null_mut();
    let mut buffer = RustPdfBuffer {
        data: ptr::null_mut(),
        len: 0,
    };
    // SAFETY: The FFI receives valid stack output records and a readable input slice.
    // Its returned engine and buffer, if any, are released in the same invocation.
    unsafe {
        if rustpdf_engine_create(&mut engine) == 0 {
            let _ =
                rustpdf_render_html(engine, data.as_ptr(), data.len(), ptr::null(), &mut buffer);
            rustpdf_buffer_free(&mut buffer);
            rustpdf_engine_destroy(engine);
        }
    }
});
