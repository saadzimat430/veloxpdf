# Fuzz targets

Use cargo-fuzz on a supported nightly toolchain. The production workspace
uses stable Rust.

```sh
cargo install cargo-fuzz --locked
cargo +nightly fuzz run html -- -max_len=32768
cargo +nightly fuzz run css -- -max_len=16384
cargo +nightly fuzz run selectors -- -max_len=8192
cargo +nightly fuzz run tables -- -max_len=512
cargo +nightly fuzz run fonts -- -max_len=131072
cargo +nightly fuzz run images -- -max_len=65536
cargo +nightly fuzz run ffi -- -max_len=32768
```

These harnesses exercise the public rendering pipeline and allocation
ownership. Use an overall fuzz-process timeout and memory limit for
third-party calls. Fuzz corpora, crash files and coverage go under
`fuzz/` and are intentionally ignored by Git.
