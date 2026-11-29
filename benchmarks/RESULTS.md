# Performance measurements

Measured on Windows x86-64 on an AMD64 Family 23 Model 96 host with Rust
1.100.1. This was a local development run of the release profile. The
engine was reused across samples.

```sh
cargo bench -p veloxpdf --bench render --locked -- --warm-up-time 0.3 --measurement-time 1 --noplot
cargo run --release -p veloxpdf --example profile -- examples/invoice.html 60 4
```

## Criterion

| Workload | Point estimate | 95% interval |
| --- | ---: | ---: |
| Short invoice table | 5.06 ms | 4.66–5.93 ms |
| Ten-section contract | 20.77 ms | 20.12–21.21 ms |
| Hundred-section report | 221.22 ms | 208.42–234.58 ms |
| 1,500-row financial table | 461.86 ms | 420.90–504.48 ms |
| Flexbox | 20.11 ms | 17.82–21.96 ms |
| Grid | 15.46 ms | 13.69–16.87 ms |
| Image-heavy report | 608.59 ms | 486.14–746.52 ms |
| Multilingual text | 25.67 ms | 22.14–32.13 ms |

The second run used explicit bundled fonts and included image-heavy and multilingual example fixtures. Development checks were running concurrently. Earlier runs used a different font configuration and cannot establish a comparable regression.

## Invoice profile

The supplied invoice produced 24,194 bytes. Engine initialization and
the first render together took 1,228.06 ms. The observed peak working set was 24.32 MiB. Each row covers 60 renders.

| Workers | Mean | Median | p95 | p99 | Documents/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 13.01 ms | 13.14 ms | 15.25 ms | 16.15 ms | 76.78 |
| 4 | 14.45 ms | 14.18 ms | 17.44 ms | 18.23 ms | 270.08 |

See the [large-document results](LARGE_DOCUMENTS.md) for CLI peak memory,
warm API latency, a headless Chrome comparison and correctness findings.
