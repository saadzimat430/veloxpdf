#!/usr/bin/env python3
"""Render the example suite using a locally built veloxpdf CLI."""

import argparse
import os
from pathlib import Path
import subprocess


HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
ASSETS = HERE / "assets"

EXAMPLES = (
    ("invoice", ()),
    ("insurance-contract", ()),
    ("financial-report", ()),
    ("employee-payslip", ()),
    ("product-catalog", ()),
    ("merged-table", ()),
    ("flex-dashboard", ()),
    ("grid-report", ()),
    ("arabic-rtl", ("--font", ASSETS / "NotoSansArabic.ttf")),
    (
        "multilingual",
        (
            "--font", ASSETS / "NotoSansArabic.ttf",
            "--font", ASSETS / "VeloxPDFExampleSansSC-Regular.otf",
            "--font", ASSETS / "VeloxPDFExampleSansJP-Regular.otf",
        ),
    ),
    ("custom-typography", ("--font", ASSETS / "IBMPlexMono-Regular.ttf")),
    (
        "maintenance-register",
        (
            "--header", "QUAY SERVICES  |  WORK CONTROL",
            "--footer", "November 2026  |  Page {page} of {pages}",
            "--header-spacing", "10mm",
            "--footer-spacing", "9mm",
            "--repeat-table-footers",
        ),
    ),
)


def main():
    binary_name = "veloxpdf.exe" if os.name == "nt" else "veloxpdf"
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--binary", type=Path, default=ROOT / "target" / "release" / binary_name
    )
    parser.add_argument("--output-dir", type=Path, default=ROOT / "output" / "pdf")
    args = parser.parse_args()
    binary = args.binary.resolve()
    if not binary.is_file():
        parser.error(f"build the release workspace or supply --binary: {binary}")
    destination = args.output_dir.resolve()
    destination.mkdir(parents=True, exist_ok=True)

    for name, options in EXAMPLES:
        target = destination / f"{name}.pdf"
        subprocess.run(
            [
                binary,
                HERE / f"{name}.html",
                "-o",
                target,
                "--base-dir",
                HERE,
                "--no-system-fonts",
                "--author",
                "veloxpdf examples",
                *options,
            ],
            check=True,
        )
        with target.open("rb") as pdf:
            if pdf.read(5) != b"%PDF-":
                raise RuntimeError(f"{target} has no PDF signature")
        print(target)


if __name__ == "__main__":
    main()
