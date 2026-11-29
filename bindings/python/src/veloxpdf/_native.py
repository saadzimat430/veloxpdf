"""ctypes declarations for ABI v1 in crates/veloxpdf-ffi/include/veloxpdf.h."""

import ctypes as C
from functools import lru_cache
import os
from pathlib import Path
import sys


class Buffer(C.Structure):
    _fields_ = [("data", C.c_void_p), ("len", C.c_size_t)]


class Font(C.Structure):
    _fields_ = [("data", C.c_char_p), ("len", C.c_size_t)]


class EngineConfig(C.Structure):
    _fields_ = [
        ("fonts", C.POINTER(Font)),
        ("font_count", C.c_size_t),
        ("max_input_bytes", C.c_size_t),
        ("max_pages", C.c_size_t),
    ]


class Options(C.Structure):
    _fields_ = [
        ("page_size", C.c_uint32),
        ("orientation", C.c_uint32),
        ("margin_mm", C.c_float),
        ("custom_width_mm", C.c_float),
        ("custom_height_mm", C.c_float),
    ]


class VeloxPdfError(RuntimeError):
    """A native loading or rendering error with a C ABI status when available."""

    def __init__(self, message: str, status: int | None = None):
        super().__init__(message)
        self.status = status


def load_library():
    override = os.environ.get("VELOXPDF_LIBRARY")
    if override:
        return _load(Path(override).expanduser().resolve())

    name = {
        "win32": "veloxpdf_native.dll",
        "darwin": "libveloxpdf_native.dylib",
        "linux": "libveloxpdf_native.so",
    }.get(sys.platform)
    if name is None:
        raise VeloxPdfError(f"No bundled VeloxPDF library for {sys.platform}.")
    path = Path(__file__).resolve().parent / "_lib" / name
    if not path.is_file():
        raise VeloxPdfError(
            "No bundled VeloxPDF library found. Install a platform wheel or set "
            "VELOXPDF_LIBRARY to the path of a local native library."
        )
    return _load(path)


@lru_cache(maxsize=1)
def _load(path: Path):
    try:
        library = C.CDLL(str(path))
        library.veloxpdf_abi_version.argtypes = []
        library.veloxpdf_abi_version.restype = C.c_uint32
        version = library.veloxpdf_abi_version()
        if version != 1:
            raise VeloxPdfError(f"VeloxPDF ABI v1 required. {path} provides v{version}.")

        library.veloxpdf_engine_create_ex.argtypes = [
            C.POINTER(EngineConfig), C.POINTER(C.c_void_p)
        ]
        library.veloxpdf_engine_create_ex.restype = C.c_int32
        library.veloxpdf_engine_destroy.argtypes = [C.c_void_p]
        library.veloxpdf_engine_destroy.restype = None
        library.veloxpdf_render_html.argtypes = [
            C.c_void_p, C.c_char_p, C.c_size_t, C.POINTER(Options), C.POINTER(Buffer)
        ]
        library.veloxpdf_render_html.restype = C.c_int32
        library.veloxpdf_buffer_free.argtypes = [C.POINTER(Buffer)]
        library.veloxpdf_buffer_free.restype = None
        library.veloxpdf_last_error.argtypes = []
        library.veloxpdf_last_error.restype = C.c_char_p
    except (OSError, AttributeError) as error:
        raise VeloxPdfError(f"Could not load the VeloxPDF library at {path}. {error}") from error
    return library


def check_status(library, status: int) -> None:
    if status:
        # c_char_p copies the thread-local string before the next native call.
        detail = library.veloxpdf_last_error()
        message = detail.decode("utf-8", errors="replace") if detail else "VeloxPDF failed."
        raise VeloxPdfError(message, status)
