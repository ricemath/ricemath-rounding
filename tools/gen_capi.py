"""Generate the C99 header from the C exports. Use --check to detect drift."""

import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TYPES = {
    "f64": "double",
    "f32": "float",
    "i32": "int32_t",
    "u32": "uint32_t",
    "i64": "int64_t",
    "usize": "size_t",
    "u8": "uint8_t",
    "Detail": "rm_rounding_detail",
    "DoubleSlice": "rm_rounding_double_slice",
    "IntSlice": "rm_rounding_int_slice",
    "UintSlice": "rm_rounding_uint_slice",
    "DoubleOutput": "rm_rounding_double_output",
    "Ratio": "rm_ratio",
