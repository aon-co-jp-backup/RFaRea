"""Set RFAREA_LIB to the absolute path of the built RFaRea shared library."""
import ctypes as c
import os
from pathlib import Path

_path = Path(os.environ["RFAREA_LIB"])
if not _path.is_absolute():
    raise ValueError("RFAREA_LIB must be an absolute path")
_lib = c.CDLL(str(_path.resolve(strict=True)))
_lib.grid_cell.argtypes = [c.c_uint32] * 3
_lib.grid_cell.restype = c.c_int32
_render = _lib.rfarea_render_text
_render.argtypes = [c.c_char_p, c.c_size_t, c.c_void_p, c.c_size_t]
_render.restype = c.c_ssize_t


def grid_cell(offset, index, columns):
    """Return the cell index, or -1 for invalid coordinates."""
    for value in (offset, index, columns):
        if type(value) is not int:
            raise TypeError("expected integers")
        if not 0 <= value <= 0xFFFFFFFF:
            return -1
    return _lib.grid_cell(offset, index, columns)


def render_text(value):
    """Escape a text node, preserving Unicode and embedded null bytes."""
    if not isinstance(value, str):
        raise TypeError("expected text")
    data = value.encode("utf-8")
    size = _render(data, len(data), None, 0)
    if size < 0:
        raise ValueError("input exceeds 1 MiB")
    buf = c.create_string_buffer(size)
    if _render(data, len(data), buf, size) != size:
        raise RuntimeError("unexpected render length")
    return buf.raw.decode("utf-8")
