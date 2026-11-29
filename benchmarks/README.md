# Java HTML-to-PDF comparison

The Java 25 Maven module compares the repository's VeloxPDF FFM binding with Playwright Java 1.58.0 (Chromium headless shell 145.0.7632.6, revision 1208), the maintained OpenHTMLtoPDF fork 1.2.0 with ICU RTL support, and iText pdfHTML 6.2.0 with iText Core 9.2.0. PDFBox 3.0.8 validates in-memory output. JMH 1.37 provides an independent single-invoice latency check. All Java dependencies are scoped to this module. The pdfHTML community stack runs under AGPL terms or a commercial license. The comparison uses the community Maven artifacts, keeps the harness source available, and publishes sample PDFs and data. Production builds do not link the benchmark dependencies. [iText licensing](https://kb.itextpdf.com/itext/what-is-the-difference-between-agpl-and-commercial) · [pdfCalligraph and complex scripts](https://kb.itextpdf.com/itext/which-languages-are-supported-in-pdfhtml). Commercial pdfCalligraph was outside this run.

## Reproduce

Use a quiet host with Java 25, Maven 3.9+, Python 3.12, and the repository's pinned Rust toolchain. Set `JAVA_HOME` to your Java 25 installation. Run from the repository root.

```powershell
cargo build --release --locked -p veloxpdf-ffi
mvn -B -f benchmarks/pom.xml compile
python -m pip install --target benchmarks/target/python -r benchmarks/requirements.txt
$env:PYTHONPATH = (Resolve-Path benchmarks/target/python).Path
$env:VELOXPDF_LIBRARY = (Resolve-Path target/release/veloxpdf_native.dll).Path
$java = Join-Path $env:JAVA_HOME 'bin/java'
$cp = 'benchmarks/target/classes;' + (Get-Content benchmarks/target/classpath.txt -Raw).Trim()
& $java -cp $cp com.microsoft.playwright.CLI install chromium --only-shell
$env:PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD = '1'
python benchmarks/run.py --out benchmarks/target/reproduction --forks 3 --warmup 8 --samples 24 --sustain 60
python benchmarks/report.py --out benchmarks/target/reproduction --site benchmarks/target/reproduction/site
& $java --enable-native-access=ALL-UNNAMED -Djava.util.logging.config.file=benchmarks/logging.properties -cp $cp org.openjdk.jmh.Main bench.Warm -rf json -rff benchmarks/target/reproduction/jmh.json
```

On Linux or macOS, set `PYTHONPATH` and `VELOXPDF_LIBRARY` with `export`, use `:` as the Java classpath delimiter, and use the release `libveloxpdf_native.so` or `libveloxpdf_native.dylib`. On Linux install Chromium OS dependencies with the Playwright CLI's `install-deps chromium` command if needed. Use a fresh output directory for each run. Serve the repository website locally with `python -m http.server 8000 --directory website/dist`.

## Published run

Windows 11 build 22631, Ryzen 7 4800H (8 cores, 16 logical processors), 15.37 GiB usable RAM, Microsoft OpenJDK 25.0.2, and Maven 3.9.11. See [host metadata and fixture hashes](results/host.json), [raw JSONL](results/raw.jsonl), [JMH JSON](results/jmh.json), [machine-readable summary](results/summary.json), [metrics CSV](results/metrics.csv), [comparison CSV](results/comparisons.csv), and [results and quality matrix](results/REPORT.md).

### Inputs and validation

The checked-in generator produces seven deterministic, offline XHTML documents. The batch workload repeats the same one-page invoice at 1, 4, 8 and 16 workers. All adapters receive identical bytes and use A4 with 15 mm margins. The fixtures embed an IBM Plex Mono face, a subset of Noto Sans Arabic for the multilingual case, and PNG images. The FFM adapter registers the same underlying font families through its native font API. The source faces and SIL OFL notices are in [examples/assets](../examples/assets).

Every timed output must parse, match the expected page count, and contain the same Unicode token counts as the source. This catches missing/duplicated text, with limitations for bidi presentation and extraction order. The independent PyMuPDF check compares representative outputs on every page for A4 geometry, expected per-page text, embedded font names, tables, Grid and Flexbox placement, and image counts and bounds. It also computes average raster difference against Chromium. The website shows first-page previews and difference images and links to the full PDFs. Raster differences can reflect normal layout and antialiasing differences. The check set does not establish full CSS conformance, detect every possible clipping defect, or substitute for Arabic shaping review.

VeloxPDF's catalog expanded from three intended pages to eleven, including image-only pages. The first-page preview alone hides that failure. OpenHTMLtoPDF stacked the Grid and Flexbox columns and extracted the Greek sample as hash marks. iText laid out the Grid columns but placed the Flexbox items together at the left and extracted the Arabic text in reverse order. Chromium visually retained Arabic text but split a word on extraction. These observations apply to the pinned versions and fixtures.

### Timing and process accounting

- Cold latency runs one invoice in a fresh JVM. It starts before process spawn and ends when the parent receives the first conversion completion, including fixture load, Java/FFM setup or Chromium launch. OS caches and the installed browser remain warm.
- Each independent fork warms each case for eight conversions per worker. The timed batch runs 24 attempted conversions at one, four and eight workers and 32 at sixteen. Each Java worker owns its renderer. Playwright keeps a browser and page per platform thread because its Java API is thread-confined. Native workers each own a handle. Each pool starts behind a barrier.
- The timer includes HTML-to-`byte[]` conversion. Input reads, representative PDF writes, and PDFBox extraction run outside the warm measurement interval. The throughput denominator includes batch scheduling and all attempts. Latency percentiles use nearest rank over successful attempts. P99 from 72 samples can be the observed maximum. Cold medians have three observations.
- Worker JVMs disable Java Util Logging and the OpenHTMLtoPDF adapter disables the library's diagnostic logger. The published OpenHTMLtoPDF rows use a dedicated three-fork rerun with diagnostics disabled. The original process rows, including the logger's disk writes, are retained in the [audit directory](results/audit).
- Sampled process-tree working set includes the JVM, native allocations, Playwright's Node driver and Chromium subprocesses. Summed RSS can count shared pages once per process. The peak is the maximum observed during warm batches. The steady estimate is the median of each fork's latter-half samples. Periodic snapshots target roughly 50 ms plus collection overhead and can miss shorter spikes or transient subprocesses. CPU sums observed cumulative user and kernel deltas and is reported per attempt. Windows accounting returned zero for some short concurrent batches, so the CPU column is unsuitable for ranking those bursts.
- After the single-worker matrix, each fork repeats invoice batches for 60 seconds including validation between batches. The report compares median working set and P50 conversion latency in the first and last quarters. This shows drift under the measured workload. It cannot establish whether drift comes from leaks, heap growth, caching, or allocator retention.
- JMH uses three forks with five one-second warmup and five one-second sample iterations per engine. It validates the PDF at invocation teardown. JMH numbers represent the separate warmed invoice cross-check and its JVM defaults. Use the process measurements for startup, CPU, memory, and concurrent throughput.
- Historical native performance tools remain available. Run `cargo bench -p veloxpdf --bench render --locked` for Criterion and see [native-only measurements](RESULTS.md) and [large-document diagnostics](LARGE_DOCUMENTS.md). These measure different paths.

Keep the raw observations when reporting results. Report incomplete worker groups and failures. Claim a speedup only for pairs with complete forks and passing rendering checks.

## Priorities from this run

1. **Fix image fragmentation around forced page breaks.** VeloxPDF produced 11 pages for the three-page catalog. Keep the fixture as a pagination regression case and check image placement on every page.
2. **Profile the 100-page document.** VeloxPDF took 146.45 ms at P50, compared with 121.86 ms for OpenHTMLtoPDF and 150.43 ms for Chromium. Measure layout, pagination, display-list replay, and serialization separately before choosing a hotspot. VeloxPDF's measured working set advantage leaves room to evaluate changes against a memory budget.
3. **Reduce the concurrent latency penalty.** Sixteen workers raised VeloxPDF throughput from 133 to 808 PDFs/s and lifted P95 from 8.98 to 21.86 ms. Profile CPU scheduling and allocator contention before tuning the worker pool.
4. **Run longer memory soaks with mixed fixtures.** The three VeloxPDF invoice runs completed 21,480 validations. First-to-last quarter working set changes ranged from −9.18 to +9.15 MiB. Use a longer run and track private memory, live heap, and native allocation retention to investigate growth.
