# VeloxPDF

[![Maven Central](https://img.shields.io/maven-central/v/io.github.saadzimat430/veloxpdf)](https://central.sonatype.com/artifact/io.github.saadzimat430/veloxpdf)

**Built in Rust. From 5,000 HTML table rows to a 117-page PDF in one second.**

That was the median render time across 12 runs with a warmed-up engine.
The same ledger peaked at 161 MiB of memory in a fresh CLI process.
[Benchmark results and methodology](benchmarks/LARGE_DOCUMENTS.md)

VeloxPDF renders HTML and CSS into paginated invoices, contracts and reports. It processes
print styles, preserves vector geometry and embeds selectable text.

The headless layout pipeline combines html5ever, Stylo, Taffy and Parley
with a paginated display list and Krilla. See the
[architecture diagram and design notes](ARCHITECTURE.md).

## Build and run

From the repository root, install the toolchain pinned in
`rust-toolchain.toml` and the native linker for your platform.

```sh
cargo build --workspace --release --locked
cargo run --release -p veloxpdf-cli -- examples/invoice.html --base-dir examples -o invoice.pdf
cargo run --release -p veloxpdf-cli -- --help
python examples/render.py
```

See the [Windows workspace build guide](docs/windows-local-build.md) for the local toolchain settings.

The release executable is `target/release/veloxpdf` on Unix and
`target/release/veloxpdf.exe` on Windows. Pass `-` as the input or output for
stdin or stdout. For example:

```sh
printf '<h1>Hello, PDF</h1>' | veloxpdf - -o hello.pdf --page-size A4 --margin 20mm
```

Use `--base-dir` to grant HTML and CSS access to relative assets under a
specific directory. `--font` and `--stylesheet` add trusted local files.
`--strict` treats resource and paint diagnostics as failures. `--verbose`
prints those diagnostics to stderr.

## Rust API

Add the `crates/veloxpdf` workspace crate as a path dependency. The build
uses downstream Blitz patches through the root Cargo manifest. An
application embedding this source from a separate workspace must carry
over the three root `[patch.crates-io]` entries.

```rust
use veloxpdf::{PageSize, PdfEngine, PdfOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = PdfEngine::new()?;
    let options = PdfOptions::builder()
        .page_size(PageSize::A4)
        .margin_mm(20.0)
        .footer("Page {page} of {pages}")
        .build()?;
    let bytes = engine.render_html("<h1>Hello, PDF</h1>", &options)?;
    std::fs::write("hello.pdf", bytes)?;
    Ok(())
}
```

Reuse the engine across requests. Its builder accepts font bytes, a custom
resource loader, and resource limits. The render API also accepts a
cancellation token and exposes recoverable diagnostics.

## C and Java 25

The shared library is named `veloxpdf_native`. See the
[C header](crates/veloxpdf-ffi/include/veloxpdf.h) for buffer ownership and
ABI v1. The Java library uses the Foreign Function & Memory API.

```java
byte[] pdf = VeloxPdf.builder()
    .html("<h1>Hello, PDF</h1>")
    .pageSize(PageSize.A4)
    .marginMm(20)
    .generate();
```

Use JDK 25 and enable native access in applications using the Java library.
Release JARs on the 0.1.1 release line bundle and load the library for the
current JVM automatically. To test a local native build, supply its path.

```sh
mvn -f bindings/java/pom.xml -Pnative-tests verify -Dveloxpdf.library=/absolute/path/libveloxpdf_native.so
```

The [Java guide](bindings/java/README.md) includes the Spring Boot
Thymeleaf report, JVM flags and platform library names.

## Compatibility and validation

See [CSS support](CSS_SUPPORT.md), [security](SECURITY.md), and
[implementation status](IMPLEMENTATION_STATUS.md) for known limits and
validated behavior. Example sources are under [examples](examples/) and
generated PDFs go to [output/pdf](output/pdf/).

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo bench -p veloxpdf --bench render --locked
```

See [performance measurements](benchmarks/RESULTS.md) and
[contribution guidelines](CONTRIBUTING.md). Original code is licensed under
[Apache 2.0](LICENSE). The downstream patches and bundled fonts retain
their respective licenses.
