# PDF regression checks

Build veloxpdf and regenerate the fixture PDFs before running the checker.
The checker needs Python with pypdf and Pillow and Poppler's pdftoppm.

```sh
python examples/render.py
python tests/visual/check.py
```

The checker verifies page counts, physical sizes, embedded fonts, selected
text and links, raster resources, and repeated table bands. It rasterizes
the pages and compares checked-in reference images using RMS pixel
distance. Pass `--rasterizer` to select a specific Poppler installation or
`--tolerance` to change the comparison tolerance.

Two fixtures currently fail exact Arabic phrase extraction. The same pages
render correctly in Poppler. Keep those assertions in place to detect
improvements to extraction.
