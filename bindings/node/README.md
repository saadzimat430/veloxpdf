# VeloxPDF for Node.js

Render HTML and CSS to a PDF buffer using the native VeloxPDF engine. The
package supports JavaScript and TypeScript in Node.js 22 and newer.

```sh
npm install veloxpdf
```

```js
import { writeFile } from 'node:fs/promises';
import { renderHtml } from 'veloxpdf';

const pdf = await renderHtml('<h1>Hello, PDF</h1>', {
  pageSize: 'A4',
  marginMm: 20,
  footer: 'Page {page} of {pages}',
});
await writeFile('hello.pdf', pdf);
```

In CommonJS, use `const { renderHtml } = require('veloxpdf')`.
`renderHtml(html, options?)` returns a promise and renders on a worker thread.
`renderHtmlSync(html, options?)` returns a buffer and blocks the calling
thread until rendering finishes. Both functions reuse an engine across calls.

The options support named paper sizes or a custom
`{ widthMm, heightMm }` size, orientation, a uniform margin or
`{ top, right, bottom, left }` margins, PDF metadata, plain-text headers
and footers, and additional CSS strings in `stylesheets`. Header and footer
text supports `{page}` and `{pages}`. CSS `@page` settings apply when the
corresponding page options are omitted.

The renderer operates offline, accepts bounded embedded resources, and
ignores document scripts. HTML strings are limited to 4 MiB of UTF-8.
[CSS support](https://github.com/saadzimat430/veloxpdf/blob/main/CSS_SUPPORT.md)

The prebuilt packages target Windows x64, macOS x64 and ARM64, and Linux
x64 and ARM64 with glibc 2.39 or newer. Keep npm optional dependencies enabled
so npm can install the binary for the current platform.

## Build from source

Install the pinned Rust toolchain and your platform's native linker. Run
these commands from the repository root.

```sh
npm --prefix bindings/node run build
npm --prefix bindings/node test
```

[npm release setup](https://github.com/saadzimat430/veloxpdf/blob/main/docs/releases.md#npm)
