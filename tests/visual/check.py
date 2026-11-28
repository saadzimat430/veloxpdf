#!/usr/bin/env python3
"""Validate example PDFs with pypdf and rasterize them with Poppler."""

import argparse
from collections import Counter
import math
from pathlib import Path
import re
import shutil
import subprocess
import sys
import unicodedata

from PIL import Image, ImageChops, ImageDraw
from pypdf import PdfReader


ROOT = Path(__file__).resolve().parents[2]
A4 = (595.28, 841.89)
A5 = (419.53, 595.28)
LETTER = (612.0, 792.0)
EXAMPLES = {
    "invoice": (A4, range(1, 2), ("Invoice NV-2026-014", "$3,900")),
    "insurance-contract": (LETTER, range(2, 3), ("Workshop insurance", "Claims and records")),
    "financial-report": (A4, range(1, 2), ("Quarterly financial review", "Operating statement")),
    "employee-payslip": (A5, range(1, 2), ("Employee payslip", "$2,040.50")),
    "product-catalog": (A4, range(3, 4), ("Field equipment catalog", "Sedge 10")),
    "merged-table": (A4, range(1, 2), ("Lab capacity matrix", "Supervisor presence required")),
    "flex-dashboard": (A4, range(1, 2), ("Service conditions", "Infrastructure")),
    "grid-report": (A4, range(1, 2), ("Distributed generation", "99.1%")),
    "arabic-rtl": (A4, range(1, 2), ("ملخص أعمال الصيانة", "FM-2026-041")),
    "multilingual": (
        A4, range(1, 2),
        ("Vérifiez les chiffres", "请核对数据并批准最终校样", "数値を確認し、最終校正", "يرجى مراجعة الأرقام"),
    ),
    "custom-typography": (A4, range(1, 2), ("Office, efficient, affine", "Latency 12.5 ms")),
    "maintenance-register": (A4, range(3, 7), ("Maintenance register", "WO-4302")),
}


def require(condition, description):
    if not condition:
        raise ValueError(description)


def normal(text):
    text = unicodedata.normalize("NFKC", text)
    text = "".join(char for char in text if unicodedata.category(char) != "Cf")
    return " ".join(text.split())


def resources(dictionary):
    direct = dictionary.get("/Resources")
    if direct is None:
        return
    entries = direct.get_object()
    yield entries
    for stream in entries.get("/XObject", {}).get_object().values() if "/XObject" in entries else ():
        form = stream.get_object()
        if form.get("/Subtype") == "/Form":
            yield from resources(form)


def embedded_fonts(resource_sets):
    names = set()
    for entries in resource_sets:
        for entry in entries.get("/Font", {}).get_object().values() if "/Font" in entries else ():
            font = entry.get_object()
            name = str(font["/BaseFont"])
            require("/ToUnicode" in font, f"{name} is missing its ToUnicode CMap")
            descendants = font.get("/DescendantFonts", [font])
            for descendant in descendants:
                descriptor = descendant.get_object().get("/FontDescriptor")
                require(descriptor is not None, f"{name} is missing its font descriptor")
                require(
                    any(field in descriptor.get_object() for field in ("/FontFile", "/FontFile2", "/FontFile3")),
                    f"{name} is missing its embedded font program",
                )
            names.add(name)
    return names


def image_count(resource_sets):
    seen = set()
    for entries in resource_sets:
        if "/XObject" not in entries:
            continue
        for stream in entries["/XObject"].values():
            if stream.get_object().get("/Subtype") == "/Image":
                seen.add((stream.idnum, stream.generation))
    return len(seen)


def links(page):
    for reference in page.get("/Annots", []):
        entry = reference.get_object()
        if entry.get("/Subtype") == "/Link" and "/A" in entry:
            uri = entry["/A"].get("/URI")
            if uri is not None:
                yield str(uri)


def validate(name, path):
    dimensions, expected_pages, strings = EXAMPLES[name]
    reader = PdfReader(path, strict=True)
    require(len(reader.pages) in expected_pages, f"unexpected page count {len(reader.pages)}")
    require(reader.metadata is not None, "missing document metadata")
    require(reader.metadata.author == "veloxpdf examples", "generated author metadata is absent")
    pages = []
    resource_sets = []
    for page in reader.pages:
        actual = (float(page.mediabox.width), float(page.mediabox.height))
        require(
            all(abs(a - b) < 0.75 for a, b in zip(actual, dimensions)),
            f"page size {actual} differs from {dimensions}",
        )
        text = normal(page.extract_text())
        require(text, "page has no extracted text")
        pages.append(text)
        resource_sets.extend(resources(page))

    text = "\n".join(pages)
    for value in strings:
        expected = normal(value)
        has_arabic = any(unicodedata.bidirectional(char) == "AL" for char in expected)
        require(
            expected in text or (has_arabic and expected[::-1] in text),
            f"missing extracted text {value!r}",
        )

    fonts = embedded_fonts(resource_sets)
    require(fonts, "no embedded fonts found")
    if name == "custom-typography":
        require(any("IBMPlexMono" in font for font in fonts), "IBM Plex Mono was not embedded")
    if name in ("arabic-rtl", "multilingual"):
        require(any("NotoSansArabic" in font for font in fonts), "Arabic font was not embedded")
    if name == "multilingual":
        for family in ("VeloxPDFExampleSansSC", "VeloxPDFExampleSansJP"):
            require(any(family in font for font in fonts), f"{family} was not embedded")
    images = image_count(resource_sets)
    require(images == int(name == "financial-report"), f"unexpected embedded image count {images}")

    if name == "invoice":
        require(
            "mailto:billing@example.com" in list(links(reader.pages[0])),
            "missing invoice billing hyperlink",
        )
    if name == "maintenance-register":
        require(
            all("Maintenance task" in page for page in pages),
            "table header is missing from a continuation page",
        )
        require(
            all("November work-order register" in page for page in pages),
            "table footer is missing from a continuation page",
        )
        require(
            all(f"Page {index} of {len(pages)}" in page for index, page in enumerate(pages, 1)),
            "printed page numbers or total page count are incorrect",
        )
        expect = Counter(f"WO-{order}" for order in range(4201, 4303))
        require(Counter(re.findall(r"WO-\d+", text)) == expect, "missing or duplicated work orders")
    return len(pages), len(fonts), images


def rasterize(source, destination, executable):
    prefix = destination / source.stem
    for old in destination.glob(f"{source.stem}-*.png"):
        old.unlink()
    subprocess.run(
        [executable, "-r", "48", "-png", source, prefix], check=True,
        capture_output=True,
    )
    return sorted(destination.glob(f"{source.stem}-*.png"))


def contact_sheet(pages, destination):
    width, height, columns = 295, 410, 4
    rows = (len(pages) + columns - 1) // columns
    canvas = Image.new("RGB", (columns * width, rows * height), "#e2e8ec")
    drawing = ImageDraw.Draw(canvas)
    for index, page in enumerate(pages):
        x = index % columns * width
        y = index // columns * height
        with Image.open(page) as image:
            preview = image.convert("RGB")
            preview.thumbnail((width - 24, height - 36))
        canvas.paste(preview, (x + (width - preview.width) // 2, y + 10))
        drawing.text((x + 12, y + height - 20), page.stem, fill="#163044")
    canvas.save(destination)


def compare_baselines(baselines, pages, tolerance):
    files = {file.name: file for file in pages}
    for baseline in sorted(baselines.glob("*.png")):
        require(baseline.name in files, f"baseline has no current page: {baseline.name}")
        with Image.open(baseline) as expected, Image.open(files[baseline.name]) as actual:
            require(expected.size == actual.size, f"raster dimensions changed: {baseline.name}")
            difference = ImageChops.difference(expected.convert("RGB"), actual.convert("RGB"))
            histogram = difference.histogram()
            square_sum = sum((index % 256) ** 2 * count for index, count in enumerate(histogram))
            rms = math.sqrt(square_sum / (3 * actual.width * actual.height))
            require(rms <= tolerance, f"{baseline.name} RMS difference {rms:.2f} > {tolerance:.2f}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input-dir", type=Path, default=ROOT / "output" / "pdf")
    parser.add_argument("--visual-dir", type=Path, default=ROOT / "tmp" / "visual")
    parser.add_argument("--rasterizer", default=shutil.which("pdftoppm"))
    parser.add_argument("--baseline-dir", type=Path, default=Path(__file__).parent / "reference")
    parser.add_argument("--tolerance", type=float, default=3.0, help="Maximum RMS pixel difference")
    args = parser.parse_args()
    if args.rasterizer is None:
        parser.error("install Poppler or pass --rasterizer")
    if not math.isfinite(args.tolerance) or args.tolerance < 0:
        parser.error("--tolerance must be finite and nonnegative")

    raster_dir = args.visual_dir / "pages"
    raster_dir.mkdir(parents=True, exist_ok=True)
    images = []
    errors = []
    for name in EXAMPLES:
        source = args.input_dir / f"{name}.pdf"
        try:
            page_count, fonts, pictures = validate(name, source)
            print(f"{name}: {page_count} pages, {fonts} embedded fonts, {pictures} raster images")
        except Exception as error:
            errors.append(f"{name}: {error}")
        if source.is_file():
            try:
                images.extend(rasterize(source, raster_dir, args.rasterizer))
            except subprocess.CalledProcessError as error:
                errors.append(f"{name}: Poppler failed: {error.stderr.decode(errors='replace')}")
    if images:
        contact_sheet(images, args.visual_dir / "contact-sheet.png")
        try:
            compare_baselines(args.baseline_dir, images, args.tolerance)
        except ValueError as error:
            errors.append(f"visual regression: {error}")
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
