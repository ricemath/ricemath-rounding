"""Write the MEX gateway table and the MATLAB wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list]
  (no option)  write matlab/generated/
  --check      regenerate in memory; fail with a diff when a file is changed or stale
  --list       print the bound function names
"""

from __future__ import annotations

import difflib
import re
import sys
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_rounding.h"
OUT = ROOT / "matlab" / "generated"
PREFIX = "rm_rounding_"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
PROTO = re.compile(r"^int32_t (rm_rounding_\w+)\((.*)\);$", re.MULTILINE)

DOCS = {
    "round_decimals": (
        "Round to a number of decimal places.",
        "decimals",
        "decimal places (integer, may be negative)",
    ),
    "round_significant": (
        "Round to a number of significant figures.",
        "figures",
        "significant figures (positive integer)",
    ),
    "round_to_multiple": (
        "Round to a multiple of a step.",
        "step",
        "step, same units as x (positive)",
    ),
    "write_fixed": (
        "Write fixed-point text with trailing zeros.",
        "decimals",
        "places after the point (integer)",
    ),
    "write_scientific": (
        "Write scientific text with an exponent after e.",
        "decimals",
        "places after the point (integer)",
    ),
    "divide_rounded": (
        "Divide two int64 numbers and round the quotient.",
        "b",
        "divisor (nonzero integer)",
    ),
}


def parse() -> list[dict]:
    """Return one record per bound function, in header order."""
    text = HEADER.read_text(encoding="utf-8")
    funcs: dict[str, dict] = {}
    exports = {m.group(1)[len(PREFIX) :] for m in PROTO.finditer(text)}
    for match in PROTO.finditer(text):
        full = match.group(1)[len(PREFIX) :]
        # This gateway binds scalar floats, not slice records or exact forms.
        if full.endswith("_batch") or any(
            full.endswith(end) and full[: -len(end)] in exports for end in ("_ratio", "_i64")
        ):
