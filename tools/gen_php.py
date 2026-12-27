"""Make php/src/declarations.h from the C header of the library."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_rounding.h"
OUTPUT = ROOT / "php" / "src" / "declarations.h"
TOP = "/* Made by tools/gen_php.py from capi/include/ricemath_rounding.h. Do not edit. */"


def declarations(text: str) -> str:
    """Return the C declarations of the header, without preprocessor lines."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    kept = []
    for raw in text.splitlines():
        line = raw.rstrip()
        if line.lstrip().startswith("#") or line.startswith("extern") or line == "}":
            continue
        if line or (kept and kept[-1]):
            kept.append(line)
    body = "\n".join(kept).strip()
    return f"{TOP}\n{body}\n"


def main() -> int:
    """Write the file, or with --check compare it. Return the exit code."""
    wanted = declarations(HEADER.read_text(encoding="utf-8"))
    if "--check" in sys.argv[1:]:
        have = OUTPUT.read_text(encoding="utf-8") if OUTPUT.is_file() else ""
        if have != wanted:
            sys.stderr.write("php/src/declarations.h is out of date: run tools/gen_php.py\n")
            return 1
        return 0
    OUTPUT.write_text(wanted, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
