# Running benchmarks

The Criterion suite uses a reusable engine and reports time per document
and throughput by input bytes. Its JSON estimates and samples are stored
under `target/criterion/html-to-pdf`.

```sh
cargo bench -p veloxpdf --bench render --locked
```

For an end-to-end CLI run, render the example suite with
`python examples/render.py`. Use an external process monitor to measure
peak process memory and record CPU, OS, font configuration and fixture
revision alongside the measurements.

See [RESULTS.md](RESULTS.md) for measurements from this workspace.
