"""Load the canonical validator, or its source shipped in a built distribution."""

from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
from typing import Protocol, cast


class _Validator(Protocol):
    def __call__(self, value: object, *, writable: bool = False) -> memoryview: ...


_source = Path(__file__).with_name("_buffer_source.py")
if not _source.is_file():
    _source = Path(__file__).resolve().parents[2] / "python/pyrmathrounding/_buffers.py"
_spec = spec_from_file_location(__name__ + "._source", _source)
if _spec is None or _spec.loader is None:
    raise ImportError("double buffer validator source is missing")
_module = module_from_spec(_spec)
_spec.loader.exec_module(_module)
doubles = cast("_Validator", _module.doubles)

__all__ = ["doubles"]
