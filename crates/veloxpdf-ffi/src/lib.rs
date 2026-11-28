//! C ABI for veloxpdf. Function and ownership contracts also appear in include/veloxpdf.h.

#![deny(unsafe_op_in_unsafe_fn)]

use std::cell::RefCell;
use std::ffi::{CString, c_char};
use std::mem::{align_of, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::slice;
use std::str;

use veloxpdf::{Orientation, PageSize, PdfEngine, PdfOptions, ResourceLimits};

const ABI_VERSION: u32 = 1;
const OK: i32 = 0;
const INVALID_ARGUMENT: i32 = 1;
const ENGINE_ERROR: i32 = 2;
const PANIC: i32 = 3;
const MAX_FONTS: usize = 256;

thread_local! {
    static LAST_ERROR: RefCell<Option<CString>> = const { RefCell::new(None) };
}

/// Opaque handle. Its pointer is owned by the caller after successful creation.
#[repr(C)]
pub struct VeloxPdfEngine {
    _private: [u8; 0],
}

struct EngineState {
    engine: PdfEngine,
    max_input_bytes: usize,
}

/// A PDF allocation owned by veloxpdf. Release it using [veloxpdf_buffer_free].
#[repr(C)]
pub struct VeloxPdfBuffer {
    pub data: *mut u8,
    pub len: usize,
}

impl VeloxPdfBuffer {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        len: 0,
    };
}

/// One borrowed font buffer for engine creation.
#[repr(C)]
pub struct VeloxPdfFont {
    pub data: *const u8,
    pub len: usize,
}

/// Engine creation inputs. Zero limit values preserve native defaults.
#[repr(C)]
pub struct VeloxPdfEngineConfig {
    pub fonts: *const VeloxPdfFont,
    pub font_count: usize,
    pub max_input_bytes: usize,
    pub max_pages: usize,
}

/// Per-render options using the discriminants defined in the C header.
#[repr(C)]
pub struct VeloxPdfOptions {
    pub page_size: u32,
    pub orientation: u32,
    pub margin_mm: f32,
    pub custom_width_mm: f32,
    pub custom_height_mm: f32,
}

struct Failure {
    code: i32,
    message: String,
}

impl Failure {
    fn invalid(message: impl ToString) -> Self {
        Self {
            code: INVALID_ARGUMENT,
            message: message.to_string(),
        }
    }

    fn engine(error: impl ToString) -> Self {
        Self {
            code: ENGINE_ERROR,
            message: error.to_string(),
        }
    }
}

fn contain_panic<T>(operation: impl FnOnce() -> T) -> Option<T> {
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(result) => Some(result),
        Err(payload) => {
            // A custom panic payload may itself panic when dropped. Contain that
            // panic as well and leave its payload untouched.
            if let Err(payload) = catch_unwind(AssertUnwindSafe(|| drop(payload))) {
                std::mem::forget(payload);
            }
            None
        }
    }
}

fn set_error(message: Option<CString>) {
    let _ = LAST_ERROR.try_with(|current| current.replace(message));
}

fn fallible(operation: impl FnOnce() -> Result<(), Failure>) -> i32 {
    match contain_panic(|| {
        set_error(None);
        match operation() {
            Ok(()) => OK,
            Err(failure) => {
                let message =
                    CString::new(failure.message.replace('\0', "\u{fffd}")).unwrap_or_default();
                set_error(Some(message));
                failure.code
            }
        }
    }) {
        Some(status) => status,
        None => {
            let _ = contain_panic(|| {
                set_error(Some(c"internal panic during native veloxpdf call".into()))
            });
            PANIC
        }
    }
}

fn valid_pointer<T>(pointer: *const T) -> bool {
    !pointer.is_null() && pointer.addr().is_multiple_of(align_of::<T>())
}

/// # Safety
///
/// Nonempty input must name initialized, readable memory for the supplied
/// length in a single allocation, with no mutation during the returned borrow.
unsafe fn input_slice<'a, T>(data: *const T, len: usize, name: &str) -> Result<&'a [T], Failure> {
    if len == 0 {
        return Ok(&[]);
    }
    if !valid_pointer(data) || len > isize::MAX as usize / size_of::<T>().max(1) {
        return Err(Failure::invalid(format!("invalid {name} buffer")));
    }
    // SAFETY: null, alignment and size are checked above. The caller provides
    // the allocation, lifetime and immutability guarantees.
    Ok(unsafe { slice::from_raw_parts(data, len) })
}

/// Returns the native ABI major version.
#[unsafe(no_mangle)]
pub extern "C" fn veloxpdf_abi_version() -> u32 {
    ABI_VERSION
}

/// Creates an engine using native defaults.
///
/// # Safety
///
/// A non-null output pointer must be aligned and writable for an engine pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn veloxpdf_engine_create(out_engine: *mut *mut VeloxPdfEngine) -> i32 {
    // SAFETY: default configuration has no input pointers.
    unsafe { veloxpdf_engine_create_ex(ptr::null(), out_engine) }
}

/// Creates an engine with optional limits and registered fonts.
///
/// # Safety
///
/// The optional configuration, its font records and every font byte buffer
/// must be aligned, readable and immutable throughout this call. The output
/// pointer must point to disjoint, aligned, writable storage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn veloxpdf_engine_create_ex(
    config: *const VeloxPdfEngineConfig,
    out_engine: *mut *mut VeloxPdfEngine,
) -> i32 {
    fallible(|| {
        if !valid_pointer(out_engine) {
            return Err(Failure::invalid("invalid engine output pointer"));
        }
        // SAFETY: output pointer was checked and the caller provides writable storage.
        unsafe { out_engine.write(ptr::null_mut()) };
        let mut limits = ResourceLimits::default();
        let mut builder = PdfEngine::builder();
        if !config.is_null() {
            if !valid_pointer(config) {
                return Err(Failure::invalid("misaligned engine configuration"));
            }
            // SAFETY: the caller provides immutable, accessible configuration storage.
            let config = unsafe { &*config };
            if config.max_input_bytes != 0 {
                limits.max_input_bytes = config.max_input_bytes;
            }
            if config.max_pages != 0 {
                limits.max_pages = config.max_pages;
            }
            if config.font_count > MAX_FONTS {
                return Err(Failure::invalid(format!(
                    "at most {MAX_FONTS} fonts may be registered"
                )));
            }
            // SAFETY: the font array is part of the caller's configuration contract.
            let fonts = unsafe { input_slice(config.fonts, config.font_count, "font array") }?;
            let mut remaining_font_bytes = limits.max_resource_bytes;
            for font in fonts {
                if font.len == 0 || font.len > limits.max_font_bytes.min(remaining_font_bytes) {
                    return Err(Failure::invalid("font length is outside the native limits"));
                }
                remaining_font_bytes -= font.len;
                // SAFETY: font bytes remain readable and immutable for this call.
                let data = unsafe { input_slice(font.data, font.len, "font") }?;
                builder = builder.register_font(data.to_vec());
            }
        }
        let max_input_bytes = limits.max_input_bytes;
        let engine = builder.limits(limits).build().map_err(Failure::engine)?;
        let engine = Box::new(EngineState {
            engine,
            max_input_bytes,
        });
        // SAFETY: output remains writable and disjoint, and the new box is owned by the caller.
        unsafe { out_engine.write(Box::into_raw(engine).cast::<VeloxPdfEngine>()) };
        Ok(())
    })
}

/// Releases an owned engine.
///
/// # Safety
///
/// A non-null handle must be a live handle from an engine creation function.
/// No other thread may use the engine after this call starts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn veloxpdf_engine_destroy(engine: *mut VeloxPdfEngine) {
    let engine = engine.cast::<EngineState>();
    if valid_pointer(engine) {
        let _ = contain_panic(|| {
            // SAFETY: the caller provides a live unique box and destroys it once.
            drop(unsafe { Box::from_raw(engine) });
        });
    }
}

fn pdf_options(options: &VeloxPdfOptions) -> Result<PdfOptions, Failure> {
    let page_size = match options.page_size {
        0 => PageSize::A4,
        1 => PageSize::A3,
        2 => PageSize::A5,
        3 => PageSize::Letter,
        4 => PageSize::Legal,
        5 => PageSize::Custom {
            width_mm: options.custom_width_mm,
            height_mm: options.custom_height_mm,
        },
        _ => return Err(Failure::invalid("unknown page size")),
    };
    let orientation = match options.orientation {
        0 => Orientation::Portrait,
        1 => Orientation::Landscape,
        _ => return Err(Failure::invalid("unknown page orientation")),
    };
    PdfOptions::builder()
        .page_size(page_size)
        .orientation(orientation)
        .margin_mm(options.margin_mm)
        .build()
        .map_err(Failure::invalid)
}

/// Renders an explicit-length UTF-8 input buffer to an owned PDF allocation.
///
/// # Safety
///
/// The engine must remain live. Input buffers and optional configuration must
/// be readable, aligned and immutable for the call. The output record must be
/// disjoint, aligned and writable with no previously owned PDF data.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn veloxpdf_render_html(
    engine: *const VeloxPdfEngine,
    html: *const u8,
    html_len: usize,
    options: *const VeloxPdfOptions,
    out_pdf: *mut VeloxPdfBuffer,
) -> i32 {
    fallible(|| {
        if !valid_pointer(out_pdf) {
            return Err(Failure::invalid("invalid PDF output pointer"));
        }
        // SAFETY: the caller provides writable, disjoint output storage.
        unsafe { out_pdf.write(VeloxPdfBuffer::EMPTY) };
        let engine = engine.cast::<EngineState>();
        if !valid_pointer(engine) {
            return Err(Failure::invalid("invalid engine handle"));
        }
        // SAFETY: the caller keeps the engine alive throughout the render.
        let engine = unsafe { &*engine };
        if html_len > engine.max_input_bytes {
            return Err(Failure::engine(format!(
                "HTML input exceeds the {}-byte limit",
                engine.max_input_bytes
            )));
        }
        // SAFETY: the input buffer satisfies the caller's UTF-8 byte slice contract.
        let html = unsafe { input_slice(html, html_len, "HTML input") }?;
        let html = str::from_utf8(html).map_err(Failure::invalid)?;
        let options = if options.is_null() {
            PdfOptions::builder().build().map_err(Failure::engine)?
        } else {
            if !valid_pointer(options) {
                return Err(Failure::invalid("misaligned rendering options"));
            }
            // SAFETY: the caller provides immutable, accessible option storage.
            pdf_options(unsafe { &*options })?
        };
        let pdf = engine
            .engine
            .render_html(html, &options)
            .map_err(Failure::engine)?;
        if pdf.is_empty() {
            return Err(Failure::engine("renderer produced an empty PDF"));
        }
        let bytes = pdf.into_boxed_slice();
        let len = bytes.len();
        let data = Box::into_raw(bytes).cast::<u8>();
        // SAFETY: the caller owns the output record. Ownership of bytes transfers here.
        unsafe { out_pdf.write(VeloxPdfBuffer { data, len }) };
        Ok(())
    })
}

/// Releases a PDF allocation and zeroes the output record.
///
/// # Safety
///
/// A non-null record must be writable, initialized and exclusively accessible.
/// Its fields are either the original owned result or both zero. No aliases of
/// the allocation may be read or freed concurrently or after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn veloxpdf_buffer_free(buffer: *mut VeloxPdfBuffer) {
    if valid_pointer(buffer) {
        let _ = contain_panic(|| {
            // SAFETY: the caller provides an initialized, exclusively accessible record.
            let buffer = unsafe { buffer.replace(VeloxPdfBuffer::EMPTY) };
            if !buffer.data.is_null() {
                let bytes = ptr::slice_from_raw_parts_mut(buffer.data, buffer.len);
                // SAFETY: a nonempty record uniquely owns a box leaked by render.
                drop(unsafe { Box::from_raw(bytes) });
            }
        });
    }
}

/// Borrows the last error on this OS thread. The pointer remains valid until
/// the next engine creation or render call on the thread, or thread exit.
#[unsafe(no_mangle)]
pub extern "C" fn veloxpdf_last_error() -> *const c_char {
    LAST_ERROR
        .try_with(|error| {
            let Ok(error) = error.try_borrow() else {
                return c"thread-local error storage is busy".as_ptr();
            };
            error
                .as_ref()
                .map_or(c"".as_ptr(), |message| message.as_ptr())
        })
        .unwrap_or(c"thread-local error storage unavailable".as_ptr())
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;
    use std::mem::MaybeUninit;

    use super::*;

    fn error_message() -> String {
        // SAFETY: the returned C string is stable on this thread until the next ABI call.
        unsafe { CStr::from_ptr(veloxpdf_last_error()) }
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn renders_and_releases_owned_bytes() {
        let mut engine = ptr::null_mut();
        let mut result = MaybeUninit::uninit();
        let html = "<p>Hello FFI café</p>";

        // SAFETY: buffers live for the call, and outputs are released once.
        unsafe {
            assert_eq!(veloxpdf_abi_version(), 1);
            assert_eq!(
                veloxpdf_engine_create(&mut engine),
                OK,
                "{}",
                error_message()
            );
            assert_eq!(
                veloxpdf_render_html(
                    engine,
                    html.as_ptr(),
                    html.len(),
                    ptr::null(),
                    result.as_mut_ptr()
                ),
                OK,
                "{}",
                error_message(),
            );
            let mut result = result.assume_init();
            assert!(slice::from_raw_parts(result.data, result.len).starts_with(b"%PDF-"));
            veloxpdf_engine_destroy(engine);
            veloxpdf_buffer_free(&mut result);
            assert!(result.data.is_null());
            assert_eq!(result.len, 0);
            veloxpdf_buffer_free(&mut result);
        }
    }

    #[test]
    fn enforces_utf8_and_html_limit_before_rendering() {
        let config = VeloxPdfEngineConfig {
            fonts: ptr::null(),
            font_count: 0,
            max_input_bytes: 4,
            max_pages: 2,
        };
        let mut engine = ptr::null_mut();
        let mut result = VeloxPdfBuffer::EMPTY;

        // SAFETY: config and all tested byte buffers live across their calls.
        unsafe {
            assert_eq!(veloxpdf_engine_create_ex(&config, &mut engine), OK);
            let invalid_utf8 = [0xff];
            assert_eq!(
                veloxpdf_render_html(
                    engine,
                    invalid_utf8.as_ptr(),
                    invalid_utf8.len(),
                    ptr::null(),
                    &mut result
                ),
                INVALID_ARGUMENT
            );
            assert!(error_message().contains("utf-8"));
            assert!(result.data.is_null());
            assert_eq!(
                veloxpdf_render_html(engine, b"12345".as_ptr(), 5, ptr::null(), &mut result),
                ENGINE_ERROR
            );
            assert!(error_message().contains("4-byte limit"));
            veloxpdf_engine_destroy(engine);
        }
    }

    #[test]
    fn reports_invalid_inputs_and_contains_panics() {
        // SAFETY: optional null inputs are explicitly tested as documented.
        unsafe {
            assert_eq!(veloxpdf_engine_create(ptr::null_mut()), INVALID_ARGUMENT);
            veloxpdf_engine_destroy(ptr::null_mut());
            veloxpdf_buffer_free(ptr::null_mut());
        }
        let message = std::thread::spawn(error_message).join().unwrap();
        assert!(message.is_empty());
        assert!(error_message().contains("output pointer"));
        assert_eq!(fallible(|| panic!("test panic containment")), PANIC);
        assert!(error_message().contains("internal panic"));
    }

    #[test]
    fn permits_concurrent_rendering_on_one_handle() {
        let mut engine = ptr::null_mut();
        // SAFETY: engine output is writable and freed after the scoped joins.
        assert_eq!(unsafe { veloxpdf_engine_create(&mut engine) }, OK);
        // SAFETY: this handle refers to an EngineState created above. The scoped
        // threads only use shared access and all finish before destruction.
        let state = unsafe { &*engine.cast::<EngineState>() };
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let engine = ptr::from_ref(state).cast::<VeloxPdfEngine>();
                    let html = b"<p>Concurrent FFI</p>";
                    let mut result = VeloxPdfBuffer::EMPTY;
                    // SAFETY: the shared engine and input are live, and result
                    // belongs to this thread until it has released the PDF.
                    unsafe {
                        assert_eq!(
                            veloxpdf_render_html(
                                engine,
                                html.as_ptr(),
                                html.len(),
                                ptr::null(),
                                &mut result,
                            ),
                            OK,
                            "{}",
                            error_message()
                        );
                        assert!(
                            slice::from_raw_parts(result.data, result.len).starts_with(b"%PDF-")
                        );
                        veloxpdf_buffer_free(&mut result);
                    }
                });
            }
        });
        // SAFETY: all threads have joined and the handle is still live.
        unsafe { veloxpdf_engine_destroy(engine) };
    }
}
