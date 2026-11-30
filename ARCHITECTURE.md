# Architecture

```mermaid
flowchart LR
  H[HTML5 parser] --> D[Blitz arena DOM]
  R[Resource policy] --> D
  D --> S[Stylo cascade]
  S --> L[Taffy layout]
  F[Parley and HarfRust] <--> L
  L --> P[Page fragments]
  L --> A[Vector display list]
  P --> K[Krilla PDF]
  A --> K
```

The main crate owns option validation, resource loading, pagination, display
list recording and PDF serialization. Blitz provides a headless html5ever
DOM and Stylo cascade with Taffy box layout and Parley inline layout.
Parley's shaping supplies the same positioned glyphs used for measurement
and paint. The downstream Blitz painter hands each run's source text and
cluster position to the recorder. Krilla serializes glyphs and embeds
Unicode maps and font subsets. Images are raster items within vector pages.

The vendored Blitz DOM adds bounded occupancy for tables using the Taffy
column/row track solver. DOM row and cell relationships remain available
to selectors. The page allocator reads the post-layout row and group
geometry to avoid ordinary rows and synthesize repeated header bands.

The display list keeps shape and text operations in paint order and
recursively prunes layers outside the requested page band. Page clipping
also applies to oversized non-text items. The allocator has a monotonic
vertical cursor and an independently enforced page budget. Flex and grid
are fragmented across vertical bands of the continuous layout. Their tracks
are laid out once and the engine does not rerun track sizing per page.

A caller shares immutable engine configuration. Every render uses a local
DOM, font context clone, resource queue and display list. The font context
clone takes the engine's only shared application-level mutex briefly.
The public crate forbids unsafe code. The C FFI crate owns C ABI pointer
access. The Node.js addon calls the public Rust API and uses NAPI-RS to
marshal JavaScript values and queue rendering on worker threads. Upstream
libraries contain their own unsafe code.

See [ADR 0001](docs/adr/0001-headless-layout-and-vector-output.md) for the
dependency and patch decisions.
