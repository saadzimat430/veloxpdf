import copy
from concurrent.futures import ThreadPoolExecutor
from io import BytesIO
from pathlib import Path
from threading import Event
import unittest
from unittest.mock import patch

from pypdf import PdfReader

from veloxpdf import Orientation, PageSize, PdfEngine, PdfOptions, VeloxPdfError, render_html

FONT = Path(__file__).resolve().parents[3] / "crates/veloxpdf/assets/NotoSans.ttf"


def read_pdf(data):
    return PdfReader(BytesIO(data))


class NativeRenderingTest(unittest.TestCase):
    def test_one_shot_str_and_utf8_bytes(self):
        for html in ("<p>Bonjour été</p>", "<p>Bonjour été</p>".encode()):
            pdf = render_html(html)
            self.assertIsInstance(pdf, bytes)
            self.assertTrue(pdf.startswith(b"%PDF-"))
            self.assertEqual(read_pdf(pdf).pages[0].extract_text(), "Bonjour été")

    def test_css_page_size_when_options_are_omitted(self):
        page = read_pdf(render_html(
            "<style>@page { size: 100mm 150mm; margin: 5mm }</style><p>CSS</p>"
        )).pages[0]
        self.assertAlmostEqual(float(page.mediabox.width), 100 * 72 / 25.4, places=2)
        self.assertAlmostEqual(float(page.mediabox.height), 150 * 72 / 25.4, places=2)

    def test_explicit_named_and_custom_page_sizes(self):
        with PdfEngine() as engine:
            options = PdfOptions(PageSize.LETTER, Orientation.LANDSCAPE, margin_mm=10)
            page = read_pdf(engine.render("<p>Letter</p>", options)).pages[0]
            self.assertAlmostEqual(float(page.mediabox.width), 792, places=2)
            self.assertAlmostEqual(float(page.mediabox.height), 612, places=2)

            options = PdfOptions(PageSize.CUSTOM, margin_mm=5,
                                 custom_width_mm=100, custom_height_mm=150)
            page = read_pdf(engine.render("<p>Custom</p>", options)).pages[0]
            self.assertAlmostEqual(float(page.mediabox.width), 100 * 72 / 25.4, places=2)
            self.assertAlmostEqual(float(page.mediabox.height), 150 * 72 / 25.4, places=2)

    def test_reuse_and_native_failures(self):
        with PdfEngine(max_input_bytes=128) as engine:
            with self.assertRaisesRegex(VeloxPdfError, "128-byte limit") as error:
                engine.render("é" * 65)
            self.assertEqual(error.exception.status, 2)
            with self.assertRaises(VeloxPdfError) as error:
                engine.render(b"\xff")
            self.assertEqual(error.exception.status, 1)
            with self.assertRaises(VeloxPdfError) as error:
                engine.render("<p>Bad margin</p>", PdfOptions(margin_mm=-1))
            self.assertEqual(error.exception.status, 1)
            self.assertEqual(len(read_pdf(engine.render("<p>Recovered</p>")).pages), 1)

    def test_page_limit(self):
        with PdfEngine(max_pages=1) as engine:
            with self.assertRaisesRegex(VeloxPdfError, "page count") as error:
                engine.render("<p>A line with enough room to shape.</p>" * 120)
            self.assertEqual(error.exception.status, 2)

    def test_font_registration(self):
        for source in (FONT, FONT.read_bytes()):
            with PdfEngine(fonts=[source]) as engine:
                page = read_pdf(engine.render("<p style='font-family:Noto Sans'>Café</p>")).pages[0]
                self.assertEqual(page.extract_text(), "Café")
        with self.assertRaises(VeloxPdfError):
            PdfEngine(fonts=[b"invalid font"])

    def test_shared_engine_across_threads(self):
        def render(index):
            content = f"Report {index}"
            page = read_pdf(engine.render(f"<p>{content}</p>")).pages[0]
            return page.extract_text()

        with PdfEngine() as engine, ThreadPoolExecutor(max_workers=4) as pool:
            self.assertEqual(list(pool.map(render, range(12))), [f"Report {i}" for i in range(12)])

    def test_close_waits_for_active_render(self):
        rendering = Event()
        resume = Event()
        waiting = Event()
        options = PdfOptions()
        native_options = options._as_native()

        def pause_render():
            rendering.set()
            if not resume.wait(10):
                raise TimeoutError("Test did not resume render.")
            return native_options

        with PdfEngine() as engine, ThreadPoolExecutor(max_workers=2) as pool:
            wait_for = engine._condition.wait_for

            def observe_close(predicate):
                waiting.set()
                return wait_for(predicate)

            with patch.object(PdfOptions, "_as_native", side_effect=pause_render):
                with patch.object(engine._condition, "wait_for", side_effect=observe_close):
                    render = pool.submit(engine.render, "<p>In flight</p>", options)
                    try:
                        self.assertTrue(rendering.wait(10))
                        closed = pool.submit(engine.close)
                        self.assertTrue(waiting.wait(10))
                        self.assertFalse(closed.done())
                        with self.assertRaisesRegex(VeloxPdfError, "closed"):
                            engine.render("<p>Rejected</p>")
                    finally:
                        resume.set()
                    self.assertTrue(render.result(timeout=10).startswith(b"%PDF-"))
                    closed.result(timeout=10)
        engine.close()
        with self.assertRaisesRegex(VeloxPdfError, "closed"):
            engine.__enter__()

    def test_rejects_invalid_limits_and_copy(self):
        for limit in (-1, 1.5, True, 1 << 64):
            with self.assertRaises(ValueError):
                PdfEngine(max_pages=limit)
        with PdfEngine() as engine, self.assertRaises(TypeError):
            copy.copy(engine)
