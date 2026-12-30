"""Load the C library with ctypes. The wheel holds the library in the adjacent _lib folder."""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path

NAMES = {
    "win32": "ricemath_rounding_capi.dll",
    "darwin": "libricemath_rounding_capi.dylib",
    # Pyodide: the C library is a wasm32-unknown-emscripten side module that ctypes can load.
    "emscripten": "libricemath_rounding_capi.so",
}


class Detail(ctypes.Structure):
    """Mirror of ``rm_rounding_detail``."""

    _fields_ = [
        ("kind", ctypes.c_int32),
        ("argument", ctypes.c_uint8 * 32),
        ("reason", ctypes.c_uint8 * 80),
    ]


def _candidates() -> list[Path]:
    name = NAMES.get(sys.platform, "libricemath_rounding_capi.so")
    here = Path(__file__).resolve().parent
    found = [here / "_lib" / name]
    env = os.environ.get("RICEMATH_ROUNDING_LIB")
    if env:
        found.append(Path(env))
    found.extend((here / name, here.parents[1] / "target" / "release" / name))
    return found


def load() -> ctypes.CDLL:
    """Return the loaded library."""
    for path in _candidates():
        if path.is_file():
            return ctypes.CDLL(str(path))
    raise OSError("ricemath_rounding_capi library not found; build capi or set RICEMATH_ROUNDING_LIB")


LIB = load()
