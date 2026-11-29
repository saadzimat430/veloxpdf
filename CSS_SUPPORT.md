# CSS and HTML support

Statuses describe the documented subset. Individual browser edge cases
are outside the scope of each entry.

| Area | Status | Behavior and coverage |
| --- | --- | --- |
| HTML5 DOM, entities and recovery | Fully supported | HTML5 tree construction, including document input and fragment text in the implicit body. `render_recovers_html_and_uses_vector_embedded_text`. |
| Type, class, ID, universal and attribute selectors | Partially supported | Delegated to Stylo with HTML name matching. CSS grouping, descendant/child/sibling combinators and `:root`, `:first-child`, `:last-child`, `:nth-child()`, `:not()` are handled by Stylo. Individual selectors lack a complete regression matrix. |
| Cascade and inheritance | Partially supported | UA and author origins, stylesheets, inline styles, specificity, important declarations, shorthand expansion and ordinary custom properties. Stylesheets inside resources use the explicit loader. The examples exercise class style and linked CSS. |
| Print media | Partially supported | Stylo resolves print media queries and uses the content viewport. Bare top-level `@page` accepts size and physical margins. Named pages, page pseudo-classes, margin boxes and stylesheet media compatibility remain incomplete. `page_size_print_rules_and_forced_breaks_are_applied`. |
| Units and expressions | Partially supported | Absolute lengths and supported layout-relative values through Stylo/Taffy, including px, pt, mm, cm, in, em, rem, %, vw and vh. Supported calc() values flow through the layout adapter. |
| Box model | Partially supported | Block and inline flow, common min/max sizes, padding, margins, dimensions, box sizing, visibility and overflow clipping. Browser-specific overflow, floats and nested formatting behavior vary. |
| Typography | Partially supported | Font families, weights and styles, shaping, fallback, line breaking, text color and decoration, and common inline alignment/white-space. Advanced font variation and decoration semantics are incomplete. See the Arabic, multilingual and custom typography examples. |
| Positioning | Partially supported | Static, relative and absolute layout and Blitz paint ordering. Fixed content has continuous-layout semantics. |
| Flexbox | Partially supported | Taffy flex layout, sizing, alignment, wrap and gap through Stylo. Fragmentation uses the resulting track geometry. See `flex-dashboard.html`. |
| Grid | Partially supported | Taffy tracks, auto placement, repeat/minmax/fr, gaps and alignment through Stylo. Named grid behavior is dependent on the adapter. See `grid-report.html`. |
| Tables | Partially supported | Bounded span occupancy, auto and fixed layout, explicit column widths, captions, groups, spacing and backgrounds. Rows and headers can be paginated. The full CSS collapsed border conflict algorithm and cell vertical alignment are unfinished. See `tests/table_layout.rs` and `maintenance-register.html`. |
| Backgrounds and borders | Partially supported | Vector fills, strokes, rounded boxes, supported gradients, image backgrounds, clipping and selected opacity layers. Conic gradients and filtered shadows are unsupported. |
| Images and SVG | Partially supported | Bounded PNG and JPEG resources and basic vector SVG painting. Nested SVG image references are disabled. SVG filters and SVG text extraction lack full support. |
| Hyperlinks | Partially supported | Text links with http, https and mailto targets. Internal destinations and arbitrary element link boxes are unsupported. |
| Break directives and line protection | Partially supported | Cascaded break-before/after and legacy aliases, break-inside avoidance, line-aware pagination and widow/orphan ranges where space permits. Left/right/recto/verso force a new page without parity handling. |
| Headers and footers | Partially supported | Plain API/CLI text with page counters and configurable spacing. Repeating table bands work for ordinary single-column page flow. CSS running elements are planned. |
| Browser execution | Unsupported | Script, events and interactive browser behavior are outside the renderer. |

Arabic text shapes and renders right to left. Exact Arabic phrase
extraction and copying can be incorrect when an extractor ignores
replacement text or reorders glyph runs. The visual checker keeps both
Arabic extraction failures visible.

The [large-document checks](benchmarks/LARGE_DOCUMENTS.md) found two further
limits. A local Noto Sans font declared under a different CSS family name
can lose text when that alias is the only requested family. Forced breaks
between image sections can leave a thin strip of the preceding image at the
top of the next page.
