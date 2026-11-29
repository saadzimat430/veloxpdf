"""Inspect representative PDFs independently of the timed JVM and PDFBox."""
from collections import Counter
from html import escape
from pathlib import Path
import shutil
import xml.etree.ElementTree as ET
import unicodedata

from PIL import Image, ImageChops, ImageOps, ImageStat
import pymupdf
from fixtures import FIX

LABEL = {"velox":"VeloxPDF","chromium":"Playwright","openhtml":"OpenHTMLtoPDF","itext":"iText pdfHTML"}
FIXTURE_LABEL = {
    "invoice": "One-page invoice",
    "complex": "Service invoice with chart",
    "report10": "Ten-page financial report",
    "document100": "Hundred-page financial document",
    "catalog": "Image-heavy product catalog",
    "layout": "Grid and Flexbox dashboard",
    "languages": "Multilingual statement",
}


def image(page, scale):
    pix = page.get_pixmap(matrix=pymupdf.Matrix(scale,scale),alpha=False)
    return Image.frombytes("RGB",(pix.width,pix.height),pix.samples)


def normalized(text):
    return Counter(c for c in unicodedata.normalize("NFKC",text) if c.isalnum())


def inspect(doc, name, pages, browser):
    issues, fonts, differences = set(), set(), []
    if len(doc)!=pages:
        issues.add(f"pagination {len(doc)}/{pages}")
    body = ET.parse(FIX/(name+".html")).find("{*}body")
    expected = list(body) if name in ("catalog","report10","document100") else [body]
    for i,page in enumerate(doc):
        if abs(page.rect.width-595.3)>1 or abs(page.rect.height-841.9)>1:
            issues.add("page size")
        words = page.get_text("words")
        if i>=len(expected) or normalized(page.get_text())!=normalized("".join(expected[i].itertext())):
            issues.add("page text")
        if any(not page.rect.contains(pymupdf.Rect(w[:4])) for w in words):
            issues.add("clipped text bounds")
        faces = [f[3].split("+")[-1] for f in page.get_fonts()]
        fonts.update(faces)
        if not any("PlexMono" in f for f in faces): issues.add("Latin face")
        if name=="languages" and not any("Arabic" in f for f in faces): issues.add("Arabic face")
        images = page.get_image_info()
        expected_images = {"complex":1,"catalog":4}.get(name,0)
        if len(images)!=expected_images: issues.add("image count")
        if any(not page.rect.contains(pymupdf.Rect(im["bbox"])) for im in images):
            issues.add("clipped image bounds")
        if name in ("invoice","complex","report10","document100"):
            rows = [w for w in words if w[4]=="Line"]
            wanted = {"invoice":2,"complex":14}.get(name,6)
            if len(rows)!=wanted or any(
                not any(abs(q[1]-r[1])<2 and q[0]>r[2] and q[4]=="Support" for q in words)
                or not any(abs(q[1]-r[1])<2 and q[0]>r[2] and q[4].endswith(".00") for q in words)
                for r in rows): issues.add("table rows")
        if name=="layout":
            positions = {w[4]:w for w in words}
            for a,b,feature in [("Revenue","Margin","grid"),("Costs","Profit","flex")]:
                if (a not in positions or b not in positions or abs(positions[a][1]-positions[b][1])>2
                        or positions[b][0]-positions[a][0]<180):
                    issues.add(feature+" columns")
        if browser and i<len(browser):
            first,second = image(page,.5),image(browser[i],.5)
            if first.size!=second.size: second=second.resize(first.size)
            differences.append(sum(ImageStat.Stat(ImageChops.difference(first,second)).mean)/3/255)
    return dict(pages=len(doc),issues=sorted(issues),fonts=sorted(fonts),
                raster_mae=round(sum(differences)/len(differences),5) if differences else None)


def build(out, site, host, raw):
    gallery = site/"gallery"
    gallery.mkdir(parents=True,exist_ok=True)
    results, sections = {}, []
    for name,meta in host["fixtures"].items():
        reference = out/"gallery"/f"{name}-chromium.pdf"
        browser = pymupdf.open(reference) if reference.exists() else None
        cards = []
        for engine,label in LABEL.items():
            stem = f"{name}-{engine}"
            pdf = out/"gallery"/(stem+".pdf")
            if not pdf.exists():
                results[name,engine] = dict(issues=["no PDF"],pages=None,fonts=[],raster_mae=None)
                cards.append(f"<article><h3>{label}</h3><p>No PDF produced</p></article>")
                continue
            shutil.copyfile(pdf,gallery/pdf.name)
            with pymupdf.open(pdf) as doc:
                q = inspect(doc,name,meta["pages"],browser)
                attempts = [s for r in raw if r.get("fixture")==name and r["engine"]==engine
                            and r["phase"]=="warm" and r["workers"]==1 for s in r["samples"]]
                if not attempts or any(s.get("error") for s in attempts):
                    q["issues"].append("timed validation")
                results[name,engine] = q
                preview = image(doc[0],1)
                preview.save(gallery/(stem+".webp"),lossless=True)
                diff_link = ""
                if browser and engine!="chromium":
                    ref = image(browser[0],1).resize(preview.size)
                    diff = ImageChops.difference(preview,ref).convert("L")
                    ImageOps.colorize(diff,"#171d21","#ffb060").save(gallery/(stem+"-diff.webp"),lossless=True)
                    diff_link = f' · <a href="gallery/{stem}-diff.webp">Pixel difference</a>'
                extra = ""
                if name == "catalog" and len(doc) > 1:
                    image(doc[1], 1).save(gallery/(stem+"-page2.webp"), lossless=True)
                    extra = (f'<details><summary>Compare page 2</summary><a href="gallery/{stem}.pdf#page=2">'
                             f'<img loading="lazy" src="gallery/{stem}-page2.webp" alt="{label} catalog page 2"></a></details>')
                issue = ", ".join(q["issues"]) or "Passed checks"
                cards.append(f'<article><h3>{label}</h3><a href="gallery/{stem}.pdf"><img loading="lazy" src="gallery/{stem}.webp" alt="{label} first page of {name}"/></a><p>{q["pages"]} pages · {escape(issue)}</p><a href="gallery/{stem}.pdf">Full PDF</a>{diff_link}{extra}</article>')
        if browser: browser.close()
        sections.append(f'<section><h2>{FIXTURE_LABEL[name]}</h2><div class="cards">{"".join(cards)}</div></section>')
    (site/"gallery.html").write_text("""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Rendering comparisons · VeloxPDF</title><link rel="stylesheet" href="report.css"><main><a href="index.html">← Measurements</a><h1>Rendering comparisons</h1><p>First pages shown at the same scale. Open a PDF for every page. Difference images highlight raster deviations against the Chromium reference, including antialiasing and layout differences.</p>"""+ "".join(sections)+"</main></html>",encoding="utf8")
    return results
