# veloxpdf development guide

The workspace implements headless HTML-to-PDF rendering in Rust. Read
[ARCHITECTURE.md](ARCHITECTURE.md) before changing the rendering pipeline and
keep [CSS_SUPPORT.md](CSS_SUPPORT.md) and
[IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) aligned with validated behavior.

- Keep page geometry in CSS pixels until PDF serialization.
- Keep source cluster ranges and shaped glyph positions together.
- Keep the default resource policy offline and reject unbounded input early.
- Exercise changes through the Rust API and CLI. Run workspace formatting,
  checks, Clippy, tests, and release builds when modifying Rust.
- Keep downstream Blitz patches localized and document them with upstream provenance.
- Update C header and Java FFM layout definitions together when changing the ABI.
- Use the independent PDF checker when layout, pagination, or painting changes.
