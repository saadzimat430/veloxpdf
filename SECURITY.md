# Security

Report vulnerabilities privately to the maintainers. Include affected
versions, the input type, and the effect. Share confidential documents only
through an agreed private channel. [GitHub security advisories](https://github.com/saadzimat430/veloxpdf/security/advisories)

## Verify dependency security

The Rust dependency audit runs on pull requests, pushes to `main`, and
weekly. Open a run for the source commit you want to verify and download
`rustsec-report`. It includes the full findings and warnings, the scanner
version, the scan time, the RustSec database revision, and a SHA-256 digest
of `Cargo.lock`. [Rust dependency audit runs](https://github.com/saadzimat430/veloxpdf/actions/workflows/security.yml)

Release runs require a passing RustSec scan before building native packages.
The Java release job checks the Maven dependency inventory against OSV before
uploading the JARs or publishing the binding. A vulnerability finding fails
the corresponding check. Download `rustsec-report` and `java-osv-report`
from the release run for your build. [Release runs](https://github.com/saadzimat430/veloxpdf/actions/workflows/release.yml)

On November 29, 2026, cargo-audit 0.23.0 found **zero known vulnerabilities**
among 369 packages in `Cargo.lock` at source commit `e42ecfd`, with no
advisories ignored. It reported two maintenance warnings for `rustybuzz`
0.20.1 and `ttf-parser` 0.25.1. [Source lockfile](https://github.com/saadzimat430/veloxpdf/blob/e42ecfd472a356f0bfd0dfd2b379d936b14ad06f/Cargo.lock) · [RustSec database revision](https://github.com/RustSec/advisory-db/tree/ab9242e9d6f90f5921c88571c444e89fe3c190fe) · [rustybuzz advisory](https://rustsec.org/advisories/RUSTSEC-2026-0206.html) · [ttf-parser advisory](https://rustsec.org/advisories/RUSTSEC-2026-0192.html)

The same day, OSV-Scanner 2.7.1 found **zero known vulnerabilities** across
47 component entries in the Maven inventory for a local VeloxPDF Java and
Spring Boot example build at the same source commit. [OSV database](https://osv.dev/)

To check a Rust checkout against the current RustSec database, run:

```sh
cargo install --locked cargo-audit --version 0.23.0
cargo audit --file Cargo.lock
```

These reports cover known advisories in the scanned dependency versions as
of the scan date. Assessments of VeloxPDF source, downstream Blitz patches,
the operating system, and the JDK require separate review. A Rust application
using the library can resolve different dependency versions and should scan
its own lockfile.

## Rendering untrusted documents

HTML is parsed as document content. The engine does not execute scripting
or event handlers. Default resource loading accepts bounded data URLs.
A caller can opt in to capability-scoped filesystem reads through
`DirectoryLoader`, which rejects absolute foreign origins, bad path
components and directory escapes. A custom loader is trusted application
code. veloxpdf provides no HTTP loader. Applications that supply one must
enforce their own address, DNS and redirect policy.

Independent limits cover HTML bytes, DOM nodes and depth, CSS token and
stylesheet complexity, resource request count and bytes, decoded image
dimensions and pixels, font size, table occupancy, layout nodes and pages.
Decoding limits apply to PNG and JPEG. Nested SVG image references are
disabled. Timeout and cancellation checks run between rendering phases
and page fragments. A single library call or custom resource callback can
continue until it returns.

These controls reduce resource exposure. Deploy renderers in restricted
worker processes when hostile inputs require hard memory and time limits.
The C ABI requires valid caller-owned buffers and serialized destruction
after outstanding calls finish.
