# VeloxPDF C ABI

Build the shared library with `cargo build --release -p veloxpdf-ffi`. Use
`include/veloxpdf.h` to compile clients. The library is named
`veloxpdf_native.dll` on Windows, `libveloxpdf_native.so` on Linux, and
`libveloxpdf_native.dylib` on macOS. Check `veloxpdf_abi_version()` for major
version compatibility when loading the library.

A successful engine creation call transfers ownership of the opaque handle.
Share a live handle across render threads and give each render its own output
record. Destroy the handle after all calls using it have finished. A successful
render transfers ownership of an independent PDF allocation. Pass the original
record to `veloxpdf_buffer_free()` when done. The call clears the record.

Inputs stay with the caller and must remain readable for the full call. Use
explicit byte lengths for UTF-8 HTML and font files. A rendering error leaves
its output record empty. Read `veloxpdf_last_error()` on the same OS thread
before the next engine creation or render call, and copy the string to retain
it. The C header specifies each return code and lifetime.

## Native smoke test

From the repository root on Linux or macOS, compile and run the smoke test
with the library alongside the client.

~~~sh
cargo build --release -p veloxpdf-ffi
cc -Icrates/veloxpdf-ffi/include crates/veloxpdf-ffi/tests/abi_smoke.c \
  -Ltarget/release -Wl,-rpath,"$PWD/target/release" -lveloxpdf_native -o target/release/veloxpdf-c-smoke
target/release/veloxpdf-c-smoke target/release/veloxpdf-c-smoke.pdf
~~~

On Windows, run these commands in a Visual Studio Developer PowerShell.

~~~powershell
cargo build --release -p veloxpdf-ffi
cl /nologo /D_CRT_SECURE_NO_WARNINGS /Icrates/veloxpdf-ffi/include `
  crates/veloxpdf-ffi/tests/abi_smoke.c `
  /Fotarget/release/veloxpdf-c-smoke.obj /Fetarget/release/veloxpdf-c-smoke.exe `
  /link target/release/veloxpdf_native.dll.lib
target/release/veloxpdf-c-smoke.exe target/release/veloxpdf-c-smoke.pdf
~~~
