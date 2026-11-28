#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use veloxpdf_native::{
        VeloxPdfBuffer, veloxpdf_buffer_free, veloxpdf_engine_create, veloxpdf_engine_destroy,
        veloxpdf_render_html,
    };
    use std::ptr;

    let mut engine = ptr::null_mut();
    let mut buffer = VeloxPdfBuffer {
        data: ptr::null_mut(),
        len: 0,
    };
    // SAFETY: The FFI receives valid stack output records and a readable input slice.
    // Its returned engine and buffer, if any, are released in the same invocation.
    unsafe {
        if veloxpdf_engine_create(&mut engine) == 0 {
            let _ =
                veloxpdf_render_html(engine, data.as_ptr(), data.len(), ptr::null(), &mut buffer);
            veloxpdf_buffer_free(&mut buffer);
            veloxpdf_engine_destroy(engine);
        }
    }
});
