# ADR 0001 — Adopt the Blitz layout pipeline and serialize vectors with Krilla

The proof of concept built Blitz's headless DOM and Krilla, generated an A4
PDF, and opened it with Poppler. Blitz exposes HTML5 parsing, Servo's Stylo
cascade, Taffy style adaptation and Parley inline layout independently of
its window and networking layers. This lets the project focus on bounded
print layout and vector output. Servo's full browser embedding would
duplicate the resource policy and pull in a substantially larger runtime
surface. An independent selector/cascade implementation would duplicate
considerable CSS behavior.

Krilla provides low-level shaped-glyph placement, font embedding and vector
PDF operations. AnyRender is a suitable initial display-list interface,
but its published glyph type drops source ranges. Keep a narrow downstream
Blitz paint patch to convey the layout run and source text. Keep table
span placement in a downstream DOM patch because its layout children and
paint order are internal upstream. Upstream source and licenses live under
`patches/`.

The native dependency matrix is based on the checked-in lockfile. Layout
uses html5ever, cssparser, selectors, Stylo, Taffy and Parley transitively.
Parley uses HarfRust and Fontique for shaping and discovery. Krilla handles
path drawing and PDF font subsets. SVG paint passes through usvg and
AnyRender. No graphics window, browser, JavaScript runtime or network client
is linked by veloxpdf.
