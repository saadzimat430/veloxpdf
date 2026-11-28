# Release artifacts

Run **Release artifacts** manually in GitHub Actions or push a `v` version tag to build packages. The workflow compiles and tests on native runners for Linux x86-64 and ARM64, Windows x86-64, and macOS x86-64 and ARM64. Consult the runs for validation on each platform.

Each native workflow artifact contains a tar archive with `veloxpdf`, the shared library, C header, and dependency notices. The MSVC package also contains the C import library. A `.sha256` file accompanies each archive. Extract the outer workflow download first, then verify the inner archive SHA-256 before extracting it.

~~~sh
sha256sum -c veloxpdf-x86_64-unknown-linux-gnu.tar.gz.sha256
tar -xzf veloxpdf-x86_64-unknown-linux-gnu.tar.gz
~~~

The `veloxpdf-java-25` artifact contains the Java binding and executable Spring Boot example JARs, with `SHA256SUMS` for both. Use the native library from the matching platform package. The binding setup guide covers JVM native-access flags and configuration. [Java binding guide](../bindings/java/README.md)

For a local native build and test run, use the pinned toolchain and locked dependency versions.

~~~sh
cargo test --workspace --locked
cargo build --workspace --release --locked
~~~

Run the C client smoke test to verify shared-library linkage on the current platform. [C ABI smoke test](../crates/veloxpdf-ffi/README.md)
