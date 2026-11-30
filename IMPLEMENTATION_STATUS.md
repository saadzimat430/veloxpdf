# Implementation status

The workspace has an end-to-end native rendering pipeline, public Rust API,
CLI, C ABI, Java FFM binding, Spring Boot example, and Python and Node.js bindings. The
renderer uses headless HTML5 and CSS layout and emits paginated vector PDF. See
[CSS support](CSS_SUPPORT.md) for compatibility limits.

## Implemented

- HTML5 parsing, a stable DOM arena, author/UA cascade and print media.
- Shaped text participating in Taffy box sizing, vector PDF text with
  embedded subsets, raster resources and basic vector SVG.
- Block, inline, flex and grid layout through Blitz. Dedicated bounded
  table occupancy for row and column spans, fixed and intrinsic widths.
- Page fragments, forced breaks, keep intervals, text-line protection,
  repeated table bands, document header/footer templates, page metadata.
- Bounded embedded resources, an optional directory capability and
  cooperative timeout and cancellation.
- A Rust library, command-line executable, C header and library, Java 25
  Maven reactor, Spring Boot 4 report endpoint, Python 3.10+ package, and
  Node.js 22+ package with asynchronous and synchronous rendering.
- Example source documents, automated renderer and table tests, independent
  structural/visual check script, and Criterion workload definitions.

## Remaining acceptance criteria

- Complete CSS border collapse conflict resolution, cell vertical alignment,
  independent per-page table fragments for complicated nested/multicolumn
  content, full widow/orphan behavior, fixed running content, and named pages.
- Additional selector/property conformance fixtures and broader Unicode,
  SVG, transform, and font alias/format coverage.
- More comprehensive malformed input fuzzing and tighter layout complexity
  bounds inside third-party calls. The timeout is cooperative.
- Stage-by-stage, tail-latency, memory and competitor benchmarks.
- Native CI and releases on all target architectures. Only executed
  platforms are considered validated.

## Verified locally on Windows x86-64

- Stable Rust 1.100.1. Workspace formatting, type checks, Clippy, 22 Rust
  tests, and the optimized build completed successfully.
- The native C smoke client loaded the release DLL and produced a
  single landscape Letter PDF, checked with Poppler.
- JDK 25.0.2 and Maven 3.9.11 passed all 10 Java and Spring tests against
  the release DLL, including real concurrent HTTP requests.
- Python 3.12 passed nine integration tests against the release DLL and
  again from an installed Windows wheel that bundled the DLL.
- Node.js 22 passed the CommonJS and ES module tests from installed npm
  tarballs. The generated landscape PDF passed an independent page geometry
  and text extraction check.
- Generated 12 PDFs and rasterized 18 pages with Poppler. The independent
  structure and extraction checker passed 10 fixtures. The two Arabic
  fixtures render correctly, but exact Arabic phrase extraction remained
  incorrect in pypdf. PDFium also showed reading-order and shared-glyph
  mapping defects. French, Latin, Chinese, and Japanese checks passed.
- Cargo-deny passed license checking. RustSec returned no vulnerability
  findings and two maintenance warnings, for rustybuzz and ttf-parser.
- Criterion and an invoice concurrency profile were measured locally.
  See [benchmark results](benchmarks/RESULTS.md).
- The [large-document benchmark](benchmarks/LARGE_DOCUMENTS.md) verified a
  5,000-row ledger, a 682-page prose report and 1,024 explicit pages. It
  also reproduced text loss with an aliased local font and image strips
  across forced page breaks.
- All seven fuzz targets passed Cargo check. Sanitizer-backed fuzz campaigns and the
  Linux/macOS release jobs were not run locally.
