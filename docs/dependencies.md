# Dependency licenses

Original VeloxPDF source is Apache-2.0. The Rust workspace also contains licensed third-party code. The list below is based on the resolved manifests in `Cargo.lock`. The native release archives include the lockfile, a dependency source inventory, and license and notice files shipped by the packages.

| Role | Resolved component | Declared license |
| --- | --- | --- |
| HTML parsing and document tree | Blitz 0.2 and html5ever 0.35 | MIT or Apache-2.0 |
| CSS parsing, selectors, and computed styles | cssparser 0.35, selectors 0.32, and Stylo 0.8 | MPL-2.0 |
| Layout | Taffy 0.9 | MIT |
| Text layout and shaping | Parley 0.6, HarfRust 0.3, and Rustybuzz 0.20 | Apache-2.0 or MIT for Parley, MIT for the shaping libraries |
| Vector PDF serialization | Krilla 0.8 | MIT or Apache-2.0 |
| Raster image and SVG processing | image 0.25 and usvg 0.45 | MIT or Apache-2.0 |
| Capability-scoped resource directory | cap-std 4 | Apache-2.0 with LLVM exception, Apache-2.0, or MIT |
| Command line parsing | Clap 4.6 | MIT or Apache-2.0 |
| Benchmark harness | Criterion 0.8 | Apache-2.0 or MIT |

Transitive package manifests also declare 0BSD, BSD-2-Clause, BSD-3-Clause, BSL-1.0, ISC, Unicode-3.0, Unlicense, and Zlib in standalone or combined SPDX expressions.

Patched Blitz DOM, Blitz HTML, and Blitz Paint sources are under `patches/blitz-dom`, `patches/blitz-html`, and `patches/blitz-paint`. Each directory retains its upstream MIT and Apache-2.0 license files. The bundled Noto Sans font is distributed under the SIL Open Font License 1.1, included as `OFL-NotoSans.txt` in native distributions and under `crates/veloxpdf/assets` in the source tree.

## MPL source availability

The native builds use the following MPL-2.0 packages. The links identify the matching source archives. The Mozilla license describes the source availability terms for executable distribution. [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/2.0/)

- [app_units 0.7.8](https://static.crates.io/crates/app_units/app_units-0.7.8.crate)
- [cssparser 0.35.0](https://static.crates.io/crates/cssparser/cssparser-0.35.0.crate)
- [cssparser-macros 0.6.1](https://static.crates.io/crates/cssparser-macros/cssparser-macros-0.6.1.crate)
- [dtoa-short 0.3.5](https://static.crates.io/crates/dtoa-short/dtoa-short-0.3.5.crate)
- [selectors 0.32.0](https://static.crates.io/crates/selectors/selectors-0.32.0.crate)
- [stylo 0.8.0](https://static.crates.io/crates/stylo/stylo-0.8.0.crate)
- [stylo_atoms 0.8.0](https://static.crates.io/crates/stylo_atoms/stylo_atoms-0.8.0.crate)
- [stylo_config 0.8.0](https://static.crates.io/crates/stylo_config/stylo_config-0.8.0.crate)
- [stylo_derive 0.8.0](https://static.crates.io/crates/stylo_derive/stylo_derive-0.8.0.crate)
- [stylo_dom 0.8.0](https://static.crates.io/crates/stylo_dom/stylo_dom-0.8.0.crate)
- [stylo_static_prefs 0.8.0](https://static.crates.io/crates/stylo_static_prefs/stylo_static_prefs-0.8.0.crate)
- [stylo_traits 0.8.0](https://static.crates.io/crates/stylo_traits/stylo_traits-0.8.0.crate)
- [to_shmem 0.2.0](https://static.crates.io/crates/to_shmem/to_shmem-0.2.0.crate)
- [to_shmem_derive 0.1.0](https://static.crates.io/crates/to_shmem_derive/to_shmem_derive-0.1.0.crate)
- [uluru 3.1.0](https://static.crates.io/crates/uluru/uluru-3.1.0.crate)
