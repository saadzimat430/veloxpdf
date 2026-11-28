# veloxpdf specification

veloxpdf accepts UTF-8 HTML and a documented CSS print subset, produces PDF
with vector graphics and selectable embedded text, and exposes the same
engine from Rust, a CLI, and native bindings. The renderer has no runtime
browser requirement. Each caller controls fonts, resource policy and
rendering limits.

## Document model

An HTML5 document tree supplies CSS cascade and computed styles. Print
layout uses the content box of a physical sheet, with 96 CSS pixels per
inch. Paged output uses 72 PDF points per inch. Author media queries
evaluate in print mode. Explicit API page size, orientation and margins
take precedence over unconditional author page rules.

## Pagination

The allocator divides continuous layout into ordered vertical fragments.
Explicit page breaks apply at supported block boundaries. Text line
intervals, normal table rows, and short avoid-break boxes are protected
where space permits. Subsequent pages through a table reserve room for a
short repeated header when its original has already appeared. Oversized
content advances by the available page band.

## Embedding

The Rust API accepts documents as strings or files and can write to a
caller-provided stream. C ABI v1 defines a fixed-width ABI surface and
explicit ownership for native PDF buffers. Java 25 calls that ABI through
FFM with native access enabled. The resource policy is applied per
engine and the resource budget per render.

See [CSS_SUPPORT.md](CSS_SUPPORT.md) for implemented behavior and
[IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) for validated scope.
