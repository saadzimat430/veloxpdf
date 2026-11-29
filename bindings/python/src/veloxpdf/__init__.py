"""Render HTML to PDF with the VeloxPDF native engine."""

from __future__ import annotations

from collections.abc import Iterable
import ctypes as C
from dataclasses import dataclass
from enum import IntEnum
import os
from pathlib import Path
from threading import Condition
from types import TracebackType
from weakref import finalize

from . import _native
from ._native import VeloxPdfError as VeloxPdfError

__all__ = ["Orientation", "PageSize", "PdfEngine", "PdfOptions", "VeloxPdfError", "render_html"]

_FontSource = bytes | str | os.PathLike[str]

# ABI v1 limits, applied before copying or reading input on the Python side.
_DEFAULT_MAX_INPUT_BYTES = 4 * 1024 * 1024
_MAX_FONT_BYTES = 16 * 1024 * 1024
_MAX_TOTAL_FONT_BYTES = 32 * 1024 * 1024
_MAX_FONTS = 256
_MAX_SIZE_T = C.c_size_t(-1).value


class PageSize(IntEnum):
    """Named paper sizes supported by the C ABI."""

    A4 = 0
    A3 = 1
    A5 = 2
    LETTER = 3
    LEGAL = 4
    CUSTOM = 5


class Orientation(IntEnum):
    PORTRAIT = 0
    LANDSCAPE = 1


@dataclass(frozen=True, slots=True)
class PdfOptions:
    """Explicit page settings in millimetres. Omit options to use CSS page settings."""

    page_size: PageSize = PageSize.A4
    orientation: Orientation = Orientation.PORTRAIT
    margin_mm: float = 20
    custom_width_mm: float = 0
    custom_height_mm: float = 0

    def _as_native(self) -> _native.Options:
        size = PageSize(self.page_size)
        if size != PageSize.CUSTOM and (self.custom_width_mm or self.custom_height_mm):
            raise ValueError("Custom dimensions require PageSize.CUSTOM.")
        return _native.Options(
            size, Orientation(self.orientation), self.margin_mm,
            self.custom_width_mm, self.custom_height_mm,
        )


def _native_fonts(fonts: Iterable[_FontSource]) -> list[_native.Font]:
    records = []
    remaining = _MAX_TOTAL_FONT_BYTES
    for source in fonts:
        if len(records) == _MAX_FONTS:
            raise ValueError(f"At most {_MAX_FONTS} fonts may be registered.")
        limit = min(_MAX_FONT_BYTES, remaining)
        if isinstance(source, bytes):
            data = source
        else:
            with Path(source).open("rb") as font:
                data = font.read(limit + 1)
        if not 0 < len(data) <= limit:
            raise ValueError("Font length is outside the native limits.")
        remaining -= len(data)
        records.append(_native.Font(data, len(data)))
    return records


class PdfEngine:
    """Reusable offline renderer. Share it across threads and close it after use."""

    def __init__(
        self,
        *,
        fonts: Iterable[_FontSource] = (),
        max_input_bytes: int = 0,
        max_pages: int = 0,
    ):
        for limit in (max_input_bytes, max_pages):
            if isinstance(limit, bool) or not isinstance(limit, int) or not 0 <= limit <= _MAX_SIZE_T:
                raise ValueError("Engine limits must be nonnegative integers that fit in size_t.")

        self._condition = Condition()
        self._active_renders = 0
        self._closing = False
        self._max_input_bytes = max_input_bytes or _DEFAULT_MAX_INPUT_BYTES
        self._library = _native.load_library()
        records = _native_fonts(fonts)
        native_fonts = (_native.Font * len(records))(*records)
        config = _native.EngineConfig(native_fonts, len(records), max_input_bytes, max_pages)
        handle = C.c_void_p()
        status = self._library.veloxpdf_engine_create_ex(C.byref(config), C.byref(handle))
        _native.check_status(self._library, status)
        self._handle = handle
        self._release = finalize(self, self._library.veloxpdf_engine_destroy, handle)
        # Daemon threads may still be rendering when exit callbacks run.
        self._release.atexit = False

    def render(self, html: str | bytes, options: PdfOptions | None = None) -> bytes:
        """Render text or UTF-8 bytes and return the complete PDF."""
        with self._condition:
            if self._closing:
                raise VeloxPdfError("The VeloxPDF engine is closed.")
            self._active_renders += 1
        try:
            if not isinstance(html, (str, bytes)):
                raise TypeError("HTML must be str or UTF-8 bytes.")
            if len(html) > self._max_input_bytes:
                raise VeloxPdfError(f"HTML input exceeds the {self._max_input_bytes}-byte limit", 2)
            data = html.encode("utf-8") if isinstance(html, str) else html
            native_options = options._as_native() if options is not None else None
            output = _native.Buffer()
            try:
                status = self._library.veloxpdf_render_html(
                    self._handle, data, len(data),
                    C.byref(native_options) if native_options is not None else None,
                    C.byref(output),
                )
                _native.check_status(self._library, status)
                return C.string_at(output.data, output.len)
            finally:
                self._library.veloxpdf_buffer_free(C.byref(output))
        finally:
            with self._condition:
                self._active_renders -= 1
                if not self._active_renders:
                    self._condition.notify_all()

    def close(self) -> None:
        """Wait for active renders and release the engine. May be called again."""
        with self._condition:
            self._closing = True
            self._condition.wait_for(lambda: self._active_renders == 0)
            self._release()

    def __enter__(self) -> PdfEngine:
        with self._condition:
            if self._closing:
                raise VeloxPdfError("The VeloxPDF engine is closed.")
            return self

    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None:
        self.close()

    def __reduce_ex__(self, protocol: int):
        raise TypeError("A VeloxPDF engine cannot be copied or pickled.")


def render_html(html: str | bytes, options: PdfOptions | None = None) -> bytes:
    """Render one document using a temporary engine."""
    with PdfEngine() as engine:
        return engine.render(html, options)
