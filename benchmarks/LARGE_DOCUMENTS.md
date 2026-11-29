# Large-document benchmark, 2026-11-29

The 5,000-row ledger took 1.33 s median in the release CLI and 1.00 s median with a reused Rust engine. PDFium recovered every row ID in order and the table header on all 117 pages. Peak CLI working set reached 161 MiB. The 682-page dense report reached 355 MiB, while the 1,024-page fixture with one line per page used 28 MiB.

## Fresh-process CLI results

Three sequential invocations per fixture on Windows x86-64 build 22631, AMD Ryzen 7 4800H. Wall time covers process launch, initialization, HTML and asset reads, rendering, writing the PDF and exit. Filesystem caches could warm. Memory is the largest OS-reported process peak working set across the three runs. Every case used strict mode and disabled system fonts. HTML sizes exclude the external assets. Dashes indicate an expected rejection with no output.

| Fixture | HTML bytes | Pages | PDF bytes | Three wall times (s) | Peak MiB |
|---|---:|---:|---:|---|---:|
| ledger-500 | 30,681 | 12 | 31,532 | 0.399, 0.375, 0.390 | 30.2 |
| ledger-2000 | 123,181 | 47 | 83,460 | 0.659, 0.583, 0.580 | 77.9 |
| ledger-5000 | 309,181 | 117 | 188,028 | 1.312, 1.332, 1.476 | 161.0 |
| pages-128 | 6,074 | 128 | 72,296 | 0.306, 0.339, 0.339 | 16.4 |
| pages-512 | 23,738 | 512 | 265,492 | 0.395, 0.393, 0.389 | 21.3 |
| pages-513 | 23,784 | — | — | 0.306, 0.311, 0.319 | 17.0 |
| pages-1024 | 47,290 | 1024 | 525,847 | 0.397, 0.398, 0.380 | 27.7 |
| input-limit-plus-0 | 4,194,304 | 1 | 6,439 | 0.425, 0.400, 0.398 | 24.7 |
| input-limit-plus-1 | 4,194,305 | — | — | 0.025, 0.026, 0.027 | 14.0 |
| dense-prose | 1,137,686 | 228 | 277,218 | 1.081, 1.035, 1.105 | 126.4 |
| dense-prose-7500 | 3,412,686 | 682 | 813,886 | 3.184, 2.959, 3.045 | 355.2 |
| image-packet | 706 | 8 | 11,534,533 | 0.698, 0.705, 0.738 | 63.4 |
| page-budget | 738 | — | — | 0.284, 0.304, 0.305 | 13.6 |
| node-budget | 30,681 | — | — | 0.319, 0.293, 0.315 | 18.1 |
| font-alias | 309,349 | 30 | 12,842 | 0.860, 0.868, 0.850 | 140.0 |

The 1,024-page fixture and 7,500-paragraph report used an explicit 1,024-page budget. The latter contains 3.25 MiB of visible prose. The exactly-4-MiB input uses an HTML comment to isolate input size from layout complexity. The image packet embeds eight distinct, deterministic 800 × 600 noise images to exercise a large binary output. Its PDF and the font-alias PDF both failed correctness checks.

## Independent checks and failures

PDFium extracted every numbered marker in order from the successful cases and every expected table header. The 228- and 682-page reports retained all 25,000 and 75,000 repeated sentences respectively. Each forced page contained its assigned ID. First, middle and last pages were rasterized and checked for ink. The suite inspects the last output of each CLI case outside the timer.

- **Input limit.** Exactly 4,194,304 bytes succeeded. One extra byte triggered the input-size diagnostic in 25–27 ms.
- **Page and DOM limits.** Exactly 512 forced pages passed under defaults. Page 513 triggered the page-count diagnostic. A separate 12-page document capped at 10 pages and a 500-row ledger capped at 300 DOM nodes also failed with their expected diagnostics. Each rejection left no output across all three runs.
- **Image pagination.** All eight IDs appeared on their expected pages. PDFium found 11 image draws. Raster checks confirmed an extra thin strip at the top content boundary on pages 4, 5 and 6.
- **Font alias.** Local regular and bold Noto Sans files were declared under the CSS family name `Bench`. With that as the body's sole family, strict mode returned success. The PDF had 30 pages, zero extractable row IDs and three blank sampled pages. Using the actual family name restored all rows with the same files. Chrome preserved all IDs under either family name.

## Reused Rust API

The release profile example initialized the engine and rendered once, then timed 12 renders serially and another 12 shared between two workers. System fonts were disabled. Latencies cover in-memory rendering. Throughput includes worker coordination.

| Fixture | Init + first render | One-worker median | One-worker docs/s | Two-worker median | Two-worker docs/s |
|---|---:|---:|---:|---:|---:|
| 5,000 ledger rows | 1.378 s | 0.999 s | 1.00 | 1.138 s | 1.69 |
| 2,500 paragraphs | 1.086 s | 0.771 s | 1.29 | 0.830 s | 2.35 |

## Headless Chrome comparison

Both programs received identical 5,000-row HTML, local regular and bold Noto Sans files, A4 pages and 15 mm margins. Both PDFs embedded both fonts. Each trial started a fresh process. Chrome 158.0.8127.89 ran headless with GPU disabled, browser headers and footers disabled, and a dedicated reused profile. One priming run per renderer was excluded. Launch order alternated. PDFium verified all IDs in order and a header on every page in every output.

| Renderer | Three fresh-process runs (s) | Median | Pages | PDF bytes |
|---|---|---:|---:|---:|
| VeloxPDF | 1.245, 1.113, 1.218 | 1.218 s | 117 | 188,028 |
| Chrome | 3.585, 3.371, 3.889 | 3.585 s | 143 | 5,477,148 |

Chrome took 2.94 times as long on this ledger. The renderers paginated differently, and Chrome included a tagged structure tree. The file sizes therefore describe different PDF structures. Chrome process-tree memory and persistent-browser latency remain unmeasured.

## Reproduction

Build the release executables and run from the repository root using Python with Pillow and pypdfium2 (tested with 13.0.0 and 5.13.0).

```sh
cargo build --release --locked -p veloxpdf-cli
cargo build --release --locked -p veloxpdf --example profile
python benchmarks/large_documents.py
target/release/examples/profile target/large-documents/ledger-5000.html 12 2
target/release/examples/profile target/large-documents/dense-prose.html 12 2
python benchmarks/large_documents.py --compare-chrome /path/to/chrome
```

The runner writes HTML, PDFs, page previews and raw JSON to `target/large-documents`. It exits nonzero when a correctness check fails. Peak working set collection runs on Windows. These measurements used the existing release binaries in the workspace at revision `6be4c75`. The CLI reported 0.1.0. The CLI SHA-256 was `4565cfd95cbf6f85704356f72c015aab6ca3b576a601f3996133648bf1f7a010` and the API profile SHA-256 was `5e12000fa3a7ad533b6af68beec3bfca1192fa9b094ad102607ab08c79b34228`.
