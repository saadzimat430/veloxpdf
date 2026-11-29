"""Deterministic, self-contained XHTML. All engines receive the same UTF-8 bytes."""
from base64 import b64encode
from pathlib import Path
import hashlib
import io
import json
from PIL import Image, ImageDraw
from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]
FIX = ROOT / "benchmarks/target/fixtures"


def uri(data, mime):
    return f"data:{mime};base64," + b64encode(data).decode()


def face(name, filename):
    data = (ROOT / "examples/assets" / filename).read_bytes()
    if name == "Noto Sans Arabic":
        font = TTFont(io.BytesIO(data), recalcTimestamp=False)
        selector = subset.Subsetter()
        selector.populate(text="مرحبا بالعالم")
        selector.subset(font)
        buf = io.BytesIO()
        font.save(buf)
        data = buf.getvalue()
    return f"@font-face{{font-family:'{name}';src:url('{uri(data, 'font/ttf')}') format('truetype')}}"


def table(n):
    rows = "".join(f"<tr><td>Line {i:03}</td><td>Support hours</td><td>{i * 40}.00</td></tr>" for i in range(1, n+1))
    return "<table><tr><th>Item</th><th>Description</th><th>Amount</th></tr>" + rows + "</table>"


def report(n):
    return "".join(f'<div class="sheet"><h1>Statement {i:03}</h1><p>Quarterly operating account</p>{table(6)}<p>Closing balance {i * 280}.00</p></div>' for i in range(1, n+1))


def catalog():
    cards = []
    for i in range(12):
        image = Image.new("RGB", (360, 150), (210-i*4, 225-i*2, 210+i))
        draw = ImageDraw.Draw(image)
        draw.rounded_rectangle((112, 24, 248, 128), 22, fill=(48+i*9, 70+i*4, 70))
        draw.ellipse((144, 36, 216, 108), fill="#eac288")
        buf = io.BytesIO()
        image.save(buf, "PNG")
        cards.append(f'<p>Model {i+1:02} / Field clock</p><img width="180" height="75" src="{uri(buf.getvalue(),"image/png")}" />')
    return "".join('<div class="sheet"><h1>Field collection</h1>' + "".join(cards[i:i+4]) + "</div>" for i in range(0,12,4))


def generate():
    FIX.mkdir(parents=True, exist_ok=True)
    chart = uri((ROOT / "examples/assets/revenue.png").read_bytes(), "image/png")
    fixtures = {
        "invoice": (1, "<h1>Invoice 0042</h1><p>North Works / Due 30 June</p>" + table(2) + "<p>Total due 120.00</p>"),
        "complex": (1, '<h1>Service invoice</h1><p>Monthly engagement</p>' + table(14) + f'<img width="240" src="{chart}" /><p>Total due 4200.00</p>'),
        "report10": (10, report(10)), "document100": (100, report(100)),
        "catalog": (3, catalog()),
        "layout": (1, '<h1>Operating dashboard</h1><div class="grid"><p>Revenue</p><p>Margin</p></div><div class="flex"><p>Costs</p><p>Profit</p></div>'),
        "languages": (1, '<h1>Regional statement</h1><p>Résumé café</p><p>Καλημέρα</p><p>Привет</p><p dir="rtl" style="font-family:Arabic">مرحبا بالعالم</p>'),
    }
    css = """@page{size:A4;margin:15mm}body{font:12px Plex;margin:0;color:#182b32}
h1,th{font-weight:normal}h1{color:#22675e;font-size:24px}p{margin:8px 0}
table{width:100%;border-collapse:collapse}td,th{text-align:left;padding:4px;border-bottom:1px solid #aabbbb}
.sheet+.sheet{page-break-before:always;break-before:page}.grid{display:grid;grid-template-columns:1fr 1fr}
.flex{display:flex;justify-content:space-between}.grid p,.flex p{background:#b8d4bf;padding:12px}"""
    manifest = {}
    for name,(pages,body) in fixtures.items():
        fonts = face("IBM Plex Mono","IBMPlexMono-Regular.ttf")
        if name == "languages":
            fonts += face("Noto Sans Arabic","NotoSansArabic.ttf")
        body = body.replace("font-family:Arabic", "font-family:Noto Sans Arabic")
        css = css.replace("12px Plex", "12px 'IBM Plex Mono'")
        html = '<html xmlns="http://www.w3.org/1999/xhtml"><head><meta charset="UTF-8" /><style>' + fonts + css + "</style></head><body>" + body + "</body></html>"
        payload = html.encode()
        (FIX / (name+".html")).write_bytes(payload)
        manifest[name] = dict(pages=pages, sha256=hashlib.sha256(payload).hexdigest())
    (FIX/"manifest.json").write_text(json.dumps(manifest,indent=2))
    return manifest


if __name__ == "__main__":
    generate()
