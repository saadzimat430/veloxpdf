# VeloxPDF

<a href="https://crates.io/crates/veloxpdf"><img src="https://crates.io/favicon.ico" width="20" height="20" alt=""> <img src="https://img.shields.io/crates/v/veloxpdf" alt="crates.io"></a>
[![Maven Central](https://img.shields.io/maven-central/v/io.github.saadzimat430/veloxpdf)](https://central.sonatype.com/artifact/io.github.saadzimat430/veloxpdf)
[![PyPI](https://img.shields.io/pypi/v/veloxpdf)](https://pypi.org/project/veloxpdf/)
[![Rust dependency audit](https://github.com/saadzimat430/veloxpdf/actions/workflows/security.yml/badge.svg?branch=main)](https://github.com/saadzimat430/veloxpdf/actions/workflows/security.yml)

**Built in Rust. From 5,000 HTML table rows to a 117-page PDF in one second.**

That was the median render time across 12 runs with a warmed-up engine.
The same ledger peaked at 161 MiB of memory in a fresh CLI process.
[Benchmark results and methodology](benchmarks/LARGE_DOCUMENTS.md)

VeloxPDF renders HTML and CSS into paginated invoices, contracts and reports. It processes
print styles, preserves vector geometry and embeds selectable text.

The headless layout pipeline combines html5ever, Stylo, Taffy and Parley
with a paginated display list and Krilla. See the
[architecture diagram and design notes](ARCHITECTURE.md).

## Use Cases

VeloxPDF is designed for high-performance, server-side
PDF generation without relying on a headless browser.

Its native Rust engine, print-oriented CSS support,
offline rendering, and multi-language bindings make it
particularly suitable for backend services and enterprise
document-processing workflows.

| Industry | Use Cases |
| --- | --- |
| Banking & Finance | Bank statements, transaction histories, portfolio reports, payment receipts |
| Insurance | Insurance policies, contracts, subscription certificates, premium notices |
| E-commerce | Invoices, order confirmations, receipts, return labels |
| ERP & Accounting | Purchase orders, financial statements, billing documents |
| Supply Chain & Logistics | Delivery notes, packing lists, shipment documents, warehouse inventories |
| Reporting & Analytics | KPI dashboards, financial reports, audit reports |
| Human Resources | Payslips, employment contracts, employee certificates |
| AI & Automation | AI-generated reports, research documents, personalized summaries |
| SaaS Platforms | Customer reports, subscription invoices, downloadable documents |
| Healthcare | Administrative reports, appointment summaries, internal documents |

### High-Volume Document Generation

Generate large batches of documents concurrently:

- Monthly bank statements
- Thousands of customer invoices
- Insurance renewal documents
- Employee payslips
- Personalized customer reports

VeloxPDF is particularly relevant when rendering latency,
throughput, and memory consumption are important.

### Microservices & Cloud-Native Applications

Embed PDF generation directly into backend services:

- Spring Boot applications
- Python and FastAPI services
- Rust backend applications
- Docker and Kubernetes workloads
- Event-driven document-processing pipelines
- Serverless functions, where native runtime compatibility
  is supported

```mermaid
flowchart LR
    A["Business Data"] --> B["HTML/CSS Template"]
    B --> C["VeloxPDF"]
    C --> D["PDF Document"]
    D --> E["Storage"]
    D --> F["Email"]
    D --> G["API Download"]
```

No Chromium installation or separate browser-rendering
service is required.

### AI Agents & Automated Reporting

Integrate VeloxPDF into AI-powered workflows to turn
generated HTML into downloadable PDF documents:

- Automated market research
- Financial analysis reports
- Business intelligence summaries
- Personalized educational materials
- LLM-generated business documents

### Privacy-Sensitive Workloads

VeloxPDF renders offline by default and does not execute
document JavaScript, making it suitable for controlled
document-processing environments.

Sensitive documents can be generated within your own
infrastructure without sending their contents to an
external PDF conversion service.

### When to Choose VeloxPDF

VeloxPDF is a strong candidate when you need:

- High-throughput PDF generation
- Low rendering latency
- Browser-free deployment
- Native performance
- Concurrent document processing
- Large, paginated tables
- Selectable multilingual text
- Vector graphics
- Rust, Java, Python, Node.js, or C integration
- Offline document rendering
- Apache 2.0 licensing

### When to Choose a Browser-Based Renderer

A browser-based renderer may be more appropriate when
you need:

- JavaScript-dependent web pages
- Client-side chart rendering
- Full browser rendering fidelity
- Unsupported CSS features

For regulated or accessibility-sensitive documents,
verify the required PDF/A, PDF/UA, digital-signature,
and archival capabilities before production deployment.

See [CSS support](CSS_SUPPORT.md) and
[implementation status](IMPLEMENTATION_STATUS.md)
for current capabilities and known limitations.

## Security

**Zero known dependency vulnerabilities found** on November 29, 2026, at
commit `e42ecfd`.

| Scan | Coverage | Findings |
| --- | --- | ---: |
| RustSec | 369 packages in the workspace lockfile | 0 vulnerabilities |
| OSV | 47 Maven component entries for the Java binding and Spring Boot example | 0 vulnerabilities |

RustSec flagged `rustybuzz` and `ttf-parser` as unmaintained. The results
cover advisories known to the scanners at the time of the scan.

VeloxPDF renders offline by default. It never executes document scripts or
event handlers, and it limits input size, document complexity, image
decoding, and page count. See the security policy for resource-loading
controls and deployment guidance for untrusted documents.

[Security policy and scan details](SECURITY.md) · [RustSec audit runs](https://github.com/saadzimat430/veloxpdf/actions/workflows/security.yml) · [Verify release reports and checksums](docs/releases.md)

## Java renderer comparison

On the measured Windows Java 25 host, VeloxPDF rendered the one-page invoice
in **7.41 ms median**, with **133 validated PDFs/s** and **130 MiB peak
sampled working set** at one worker. At 16 workers it reached **808 PDFs/s**.
All four engines passed the invoice rendering checks.

![Measured single-worker invoice latency, throughput, and process-tree memory](website/dist/benchmarks/invoice.svg)

| Compared with | Median invoice speedup | Peak working set reduction | Throughput gain |
| --- | ---: | ---: | ---: |
| Playwright Java | 3.58× | 70.3% | 274.9% |
| OpenHTMLtoPDF | 2.98× | 15.7% | 208.9% |
| iText pdfHTML | 9.93× | 46.0% | 911.5% |

OpenHTMLtoPDF led the 100-page workload with a 121.86 ms median compared
with 146.45 ms for VeloxPDF. VeloxPDF used 46.5% less peak working set in
that case. The image-heavy catalog exposed a VeloxPDF pagination failure
and was excluded from speedup claims.

[Full results and rendering checks](benchmarks/results/REPORT.md) · [Reproduction commands](benchmarks/README.md) · [Raw measurements](benchmarks/results/raw.jsonl)

### Feature comparison

✅ Available or passed the named fixture · ❌ Unavailable or failed the named fixture · ⌛ Current gap with room for future improvement

| Feature | VeloxPDF | Playwright Java | OpenHTMLtoPDF | iText pdfHTML |
| --- | :---: | :---: | :---: | :---: |
| Renders without a browser process | ✅ | ❌ | ✅ | ✅ |
| Runs page JavaScript before printing | ❌ | ✅ | ❌ | ❌ |
| Tagged PDF output | ❌ | ✅ | ✅ | ✅ |
| Grid columns in the dashboard fixture | ✅ | ✅ | ❌ | ✅ |
| Flexbox spacing in the dashboard fixture | ✅ | ✅ | ❌ | ❌ |
| Selectable multilingual text passes extraction checks | ✅ | ❌ | ❌ | ❌ |
| Image-heavy catalog matches expected pagination | ⌛ | ✅ | ✅ | ✅ |

Fixture marks apply to the benchmarked versions and inputs. The multilingual
row checks text extraction, which can fail even when the text looks right.
Tagged PDF output alone does not establish PDF/UA conformance.
[Rendering checks](benchmarks/results/REPORT.md#rendering-compatibility) ·
[VeloxPDF CSS coverage](CSS_SUPPORT.md) ·
[Playwright Java](https://playwright.dev/java/docs/api/class-page#page-pdf) ·
[OpenHTMLtoPDF](https://github.com/openhtmltopdf/openhtmltopdf) ·
[iText pdfHTML 6.2.0](https://kb.itextpdf.com/itext/release-pdfhtml-6-2-0) ·
[iText JavaScript behavior](https://kb.itextpdf.com/itext/evaluating-js-with-pdfhtml)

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

Install the library with `cargo add veloxpdf`. For a local checkout, use
`crates/veloxpdf` as a path dependency.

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

## Python

Install VeloxPDF from PyPI. The wheel bundles the native library and supports
Python 3.10 or later.

```sh
python -m pip install veloxpdf
```

[VeloxPDF on PyPI](https://pypi.org/project/veloxpdf/)

```python
from pathlib import Path
from veloxpdf import render_html

Path("hello.pdf").write_bytes(render_html("<h1>Hello, PDF</h1>"))
```

The [Python guide](bindings/python/README.md) covers installation, reusable
engines, page options, font registration, and local development.

## Node.js

The `veloxpdf` npm package supports Node.js 22+ with ES modules, CommonJS, and
TypeScript declarations. The asynchronous API renders on a worker thread and
returns a PDF buffer.

```js
import { writeFile } from 'node:fs/promises';
import { renderHtml } from 'veloxpdf';

await writeFile('hello.pdf', await renderHtml('<h1>Hello, PDF</h1>'));
```

See the [Node.js guide](bindings/node/README.md) for installation, page
options, supported platforms, and source builds.

## Compatibility and validation

See [CSS support](CSS_SUPPORT.md), [security](SECURITY.md), and
[implementation status](IMPLEMENTATION_STATUS.md) for known limits and
validated behavior. Example sources are under [examples](examples/) and
generated PDFs go to [output/pdf](output/pdf/).

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy -p veloxpdf -p veloxpdf-cli -p veloxpdf-ffi -p veloxpdf-node --all-targets --locked --no-deps -- -D warnings
cargo test --workspace --locked
cargo bench -p veloxpdf --bench render --locked
```

See [performance measurements](benchmarks/RESULTS.md) and
[contribution guidelines](CONTRIBUTING.md). Original code is licensed under
[Apache 2.0](LICENSE). The downstream patches and bundled fonts retain
their respective licenses.
