# Security

Report vulnerabilities privately through the repository's security
advisories after publishing this project. Include affected versions, the
input type, and the effect. Share confidential documents only through an
agreed private channel.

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
