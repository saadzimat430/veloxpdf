"""Run the release CLI on deterministic large documents. Requires Pillow and pypdfium2."""

import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import random
import re
import shutil
import subprocess
import time

from PIL import Image
import pypdfium2 as pdfium


ROOT = Path(__file__).resolve().parents[1]
STYLE = """<meta charset=utf-8><style>@page {size:A4;margin:15mm}
body {font:14px sans-serif} section+section {break-before:page}
table {border-spacing:0} td,th {padding:3px} p {margin:4px}</style>"""


def page_series(count):
    return ''.join(f'<section>ID{i:05} Quarterly statement</section>' for i in range(count))


def ledger(count):
    rows = (f'<tr><td>ID{i:05}</td><td>Ledger entry</td><td>{i}.00</td></tr>'
            for i in range(count))
    return '<table><thead><tr><th>Account</th><th>Description</th><th>Amount</th></tr></thead><tbody>' + ''.join(rows) + '</tbody></table>'


def fixtures(out):
    for n in (500, 2000, 5000):
        yield f'ledger-{n}', ledger(n), n, None, [], None
    for n in (128, 512, 513):
        yield f'pages-{n}', page_series(n), n, n, [], 'page' if n == 513 else None
    yield 'pages-1024', page_series(1024), 1024, 1024, ['--max-pages', '1024'], None
    prefix = STYLE + '<p>ID00000</p><!--'
    for delta in (0, 1):
        padding = 'x' * (4 * 1024**2 + delta - len(prefix) - 3)
        yield f'input-limit-plus-{delta}', prefix[len(STYLE):] + padding + '-->', 1, 1, [], 'exceeds the 4194304-byte limit' if delta else None
    count = 2500
    prose = ''.join(f'<p>ID{i:05} ' + 'Quarterly operating results and cash flows. ' * 10 + '</p>' for i in range(count))
    yield 'dense-prose', prose, count, None, [], None
    prose = ''.join(f'<p>ID{i:05} ' + 'Quarterly operating results and cash flows. ' * 10 + '</p>' for i in range(7500))
    yield 'dense-prose-7500', prose, 7500, None, ['--max-pages', '1024'], None
    rng = random.Random(430)
    sections = []
    for i in range(8):
        name = f'noise-{i}.png'
        Image.frombytes('RGB', (800, 600), rng.randbytes(800 * 600 * 3)).save(out / name)
        sections.append(f'<section>ID{i:05}<br><img width="480" src="{name}"></section>')
    yield 'image-packet', ''.join(sections), 8, 8, [], None
    yield 'page-budget', page_series(12), 12, None, ['--max-pages', '10'], 'page'
    yield 'node-budget', ledger(500), 500, None, ['--max-nodes', '300'], 'node'
    yield 'font-alias', font_css(out, 'Bench') + ledger(5000), 5000, None, [], None


def font_css(out, family='Noto Sans'):
    for font in ('NotoSans.ttf', 'NotoSans-Bold.ttf'):
        shutil.copyfile(ROOT / 'crates/veloxpdf/assets' / font, out / font)
    return (f"<style>@font-face{{font-family:'{family}';src:url(NotoSans.ttf)}}"
            f"@font-face{{font-family:'{family}';src:url(NotoSans-Bold.ttf);font-weight:bold}}"
            f"body{{font-family:'{family}'}}</style>")


def compare_chrome(out, cli, chrome, runs):
    html = out / 'named-family.html'
    html.write_bytes((STYLE + font_css(out) + ledger(5000)).encode())
    results = []
    for trial in range(runs + 1):
        for engine in (('velox', 'chrome') if trial % 2 == 0 else ('chrome', 'velox')):
            pdf = out / f'named-{engine}-{trial}.pdf'
            pdf.unlink(missing_ok=True)
            if engine == 'chrome':
                command = [chrome, '--headless', '--disable-gpu', '--disable-background-networking',
                           '--no-first-run', '--no-default-browser-check', '--no-pdf-header-footer',
                           f'--user-data-dir={out / "chrome-bench-profile"}',
                           f'--print-to-pdf={pdf}', html.as_uri()]
            else:
                command = [cli, html, '--no-system-fonts', '--strict', '--base-dir', out, '-o', pdf]
            start = time.perf_counter()
            subprocess.run(command, check=True, timeout=90, capture_output=True)
            seconds = time.perf_counter() - start
            check = inspect(pdf, 5000, None, True)
            results.append(dict(engine=engine, trial=trial, seconds=seconds, **check))
            print(engine, trial, round(seconds, 3), check['pages'], check['ordered'], flush=True)
    (out / 'browser-comparison.json').write_text(json.dumps(results, indent=2))
    return int(any(not r['ordered'] or r['blank_sample_pages'] or r['missing_header_pages']
                   for r in results))


def windows_peak(process):
    # PROCESS_MEMORY_COUNTERS uses two DWORDs followed by eight SIZE_T fields.
    class Counters(ctypes.Structure):
        _fields_ = [('cb', ctypes.c_uint32), ('faults', ctypes.c_uint32),
                    ('peak', ctypes.c_size_t), ('remaining', ctypes.c_size_t * 7)]
    data = Counters()
    data.cb = ctypes.sizeof(data)
    if not ctypes.windll.psapi.GetProcessMemoryInfo(ctypes.c_void_p(int(process._handle)),
                                                   ctypes.byref(data), data.cb):
        raise ctypes.WinError()
    return data.peak


def inspect(path, count, page_count, ledger_case):
    markers = []
    missing_headers = []
    blank = []
    misplaced = []
    images = 0
    image_strip_pages = []
    phrases = 0
    with pdfium.PdfDocument(path) as doc:
        pages = len(doc)
        for i in range(pages):
            page = doc[i]
            layer = page.get_textpage()
            content = layer.get_text_bounded()
            page_ids = re.findall(r'ID[0-9]{5}', content)
            markers.extend(page_ids)
            if page_count == count and page_ids != [f'ID{i:05}']:
                misplaced.append(i + 1)
            if path.stem == 'image-packet':
                images += sum(1 for _ in page.get_objects(filter=[pdfium.raw.FPDF_PAGEOBJ_IMAGE]))
                # At the 15 mm top margin, to the right of the ID, the page should be white.
                bitmap = page.render(scale=2.75)
                strip = bitmap.to_pil().crop((300, 116, 900, 119)).convert('L')
                if strip.getextrema()[0] < 200:
                    image_strip_pages.append(i + 1)
                bitmap.close()
            if path.stem.startswith('dense-prose'):
                phrases += ' '.join(content.split()).count('Quarterly operating results and cash flows.')
            if ledger_case and 'Account' not in content:
                missing_headers.append(i + 1)
            layer.close()
            if i in (0, pages // 2, pages - 1):
                bitmap = page.render(scale=0.75)
                preview = bitmap.to_pil().convert('L')
                if preview.getextrema()[0] >= 240:
                    blank.append(i + 1)
                preview.save(path.with_name(f'{path.stem}-p{i+1}.png'))
                bitmap.close()
            page.close()
    expected = [f'ID{i:05}' for i in range(count)]
    return dict(pages=pages, pdf_bytes=path.stat().st_size, markers=len(markers),
                missing=len(set(expected)-set(markers)), extra=len(markers)-len(set(markers)),
                ordered=markers == expected, missing_header_pages=missing_headers,
                blank_sample_pages=blank, misplaced_pages=misplaced, images=images,
                image_strip_pages=image_strip_pages, phrases_within_pages=phrases,
                page_count_ok=page_count in (None, pages))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', type=Path, default=ROOT / 'target/large-documents')
    parser.add_argument('--cli', type=Path, default=ROOT / 'target/release' / ('veloxpdf.exe' if os.name == 'nt' else 'veloxpdf'))
    parser.add_argument('--runs', type=int, default=3)
    parser.add_argument('--compare-chrome', type=Path, help='Run only the matched-font browser comparison')
    args = parser.parse_args()
    if args.runs < 1:
        parser.error('--runs must be positive')
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    if args.compare_chrome:
        return compare_chrome(out, args.cli, args.compare_chrome, args.runs)
    results = []
    for name, body, count, pages, flags, error in fixtures(out):
        html = out / (name + '.html')
        pdf = html.with_suffix('.pdf')
        html.write_bytes((STYLE + body).encode())
        row = dict(name=name, input_bytes=html.stat().st_size, runs=[], expected_error=error)
        for _ in range(args.runs):
            pdf.unlink(missing_ok=True)
            start = time.perf_counter()
            process = subprocess.Popen([args.cli, html, '-o', pdf, '--no-system-fonts',
                                        '--strict', '--base-dir', out, *flags], stderr=subprocess.PIPE)
            try:
                _, stderr = process.communicate(timeout=90)
            except subprocess.TimeoutExpired:
                process.kill()
                _, stderr = process.communicate()
                stderr += b' external timeout'
            elapsed = time.perf_counter() - start
            run = dict(seconds=elapsed, code=process.returncode, stderr=stderr.decode(errors='replace').strip(),
                       output=pdf.exists())
            if os.name == 'nt':
                run['peak_bytes'] = windows_peak(process)
            row['runs'].append(run)
        if pdf.exists() and process.returncode == 0:
            row.update(inspect(pdf, count, pages, name.startswith('ledger')))
        if error:
            row['passed'] = all(r['code'] != 0 and not r['output'] and error in r['stderr'].lower()
                                for r in row['runs'])
        else:
            row['passed'] = (all(r['code'] == 0 and r['output'] for r in row['runs'])
                             and row.get('ordered') and row['page_count_ok']
                             and not row['blank_sample_pages'] and not row['missing_header_pages']
                             and not row['misplaced_pages']
                             and not row['image_strip_pages']
                             and (not name.startswith('dense-prose') or row['phrases_within_pages'] == count * 10)
                             and (name != 'image-packet' or row['images'] == count))
        results.append(row)
        (out / 'results.json').write_text(json.dumps(results, indent=2))
        print(name, row['passed'], row.get('pages'), row['runs'][-1], flush=True)
    print('CLI SHA256:', hashlib.sha256(args.cli.read_bytes()).hexdigest())
    return 0 if all(row['passed'] for row in results) else 1


if __name__ == '__main__':
    raise SystemExit(main())
