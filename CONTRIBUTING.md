# Contributing

Install the Rust toolchain pinned in `rust-toolchain.toml` and a native
linker. Java work also requires JDK 25 and Maven 3.9.

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

Run `python examples/render.py` after a release build to regenerate example
PDFs. Review layout changes with Poppler and compare extracted text using an
independent PDF parser. Use `cargo bench -p veloxpdf --bench render` for the
Criterion suite. Include measured hardware and invocation details when
reporting results.

When modifying an upstream patch, preserve its license and provenance,
explain the smallest downstream change and add coverage for its integration.
