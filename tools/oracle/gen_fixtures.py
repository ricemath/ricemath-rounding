"""Write tests/fixtures/values.tsv and its MANIFEST: python3 -I tools/oracle/gen_fixtures.py.

The generator uses the Python modules `decimal` and `fractions` on the exact value of each
float.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list
items by a comma. No route calls the crate.
"""

import decimal
import hashlib
import math
import platform
import struct
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "values.tsv"
ROWS: list[str] = []


def text(value: object) -> str:
    """Give the text of an argument: a list becomes items with commas."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def row(name: str, args: list[object], value: object, *, error: str = "", scale: str = "") -> None:
    """Add one fixture row."""
    joined = ";".join(text(a) for a in args)
    ROWS.append("\t".join([name, joined, error, text(value), scale]))


MODES = {
    "half_even": decimal.ROUND_HALF_EVEN,
    "half_up": decimal.ROUND_HALF_UP,
    "half_down": decimal.ROUND_HALF_DOWN,
    "up": decimal.ROUND_UP,
    "down": decimal.ROUND_DOWN,
    "ceiling": decimal.ROUND_CEILING,
    "floor": decimal.ROUND_FLOOR,
}
VALUES = [0.0, 0.5, 1.5, 2.5, 0.125, 2.675, 1.005, 0.1, 0.045, 9.995, 99.5, 1250.0, 1350.0]
VALUES += [123456.789, 1e-7, 5e-324, 1e22, 1.7976931348623157e308, 0.3, 1e15 + 0.5, 4.35, 49.0]
decimal.getcontext().prec = 1500
decimal.getcontext().Emax = 5000
decimal.getcontext().Emin = -5000


def single(x: float) -> float:
    """Give the f32 value nearest to `x`."""
    return struct.unpack("f", struct.pack("f", x))[0]


def shortest_single(x: float) -> str:
    """Give the shortest text that reads back as the same f32."""
    return next(t for t in (f"{x:.{d}e}" for d in range(9)) if single(float(t)) == x)


def nearest_single(d: Decimal) -> float:
    """Round an exact decimal to f32 one time: compare the neighbours of a first guess."""
    guess = single(float(d))
    bits = struct.unpack("I", struct.pack("f", abs(guess)))[0]
    near = [struct.unpack("f", struct.pack("I", max(0, bits + k)))[0] for k in (-1, 0, 1)]
    best = min(near, key=lambda v: (abs(Decimal(v) - abs(d)), struct.pack("f", v)[0] & 1))
    return math.copysign(best, guess)


def add(name: str, x: float, arg: object, mode: str, results: tuple[Decimal, Decimal]) -> None:
    """Add the rows of the two readings for f64."""
    for reading, value in zip(("exact", "shortest"), results, strict=True):
        found = math.copysign(float(value), x)
        error = "overflow" if math.isinf(found) else ""
        row(name, ["f64", x, arg, mode, reading], "" if error else found, error=error)


def places() -> None:
    """Round to decimal places with the decimal module."""
    for size in VALUES:
        for x in (size, -size):
            for places_kept in (-309, -3, -2, -1, 0, 1, 2, 3, 8, 324):
                unit = Decimal(1).scaleb(-places_kept)
                for mode, rule in MODES.items():
                    read = (Decimal(x), Decimal(repr(x)))
                    done = tuple(d.quantize(unit, rounding=rule) for d in read)
                    add("round_decimals", x, places_kept, mode, done)
    for size in (0.5, 2.675, 1.005, 0.1, 16777216.0, 1250.0, 0.045):
        x = single(size)
        for places_kept in (-2, 0, 1, 2, 3):
            for mode, rule in MODES.items():
                read = (("exact", Decimal(x)), ("shortest", Decimal(shortest_single(x))))
                for reading, d in read:
                    done = d.quantize(Decimal(1).scaleb(-places_kept), rounding=rule)
                    args = ["f32", x, places_kept, mode, reading]
                    row("round_decimals", args, nearest_single(done))


def figures() -> None:
    """Round to significant figures with the decimal module."""
    for size in VALUES[1:]:
        for x in (size, -size):
            for kept in (1, 2, 3, 6, 15):
                for mode, rule in MODES.items():
                    with decimal.localcontext(prec=kept, rounding=rule):
                        done = (+Decimal(x), +Decimal(repr(x)))
                    add("round_significant", x, kept, mode, done)


def multiples() -> None:
    """Round to a multiple with exact quotients."""
    for size in (0.3, 7.5, 2.5, 1.25, 10.0, 0.7, 123.456):
        for x in (size, -size):
            for step in (0.05, 0.25, 0.5, 5.0, 3.0):
                for mode, rule in MODES.items():
                    exact = (Decimal(x), Decimal(step))
                    shortest = (Decimal(repr(x)), Decimal(repr(step)))
                    done = tuple(
                        (a / b).quantize(Decimal(1), rounding=rule) * b
                        for a, b in (exact, shortest)
                    )
                    add("round_to_multiple", x, step, mode, done)


def integers() -> None:
    """Divide integers with each rounding mode."""
    for a in (0, 1, 5, 7, 15, 25, 100, 2**63 - 1, 9007199254740993):
        for b in (1, 2, 3, 10, 7):
            for x, y in ((a, b), (-a, b), (a, -b)):
                for mode, rule in MODES.items():
                    whole = Fraction(x, y)
                    down = abs(whole.numerator) // whole.denominator
                    part = abs(whole) - down
                    d = Decimal(down) + (Decimal("0.5") if part == Fraction(1, 2) else 0)
                    if part not in (0, Fraction(1, 2)):
                        d = Decimal(down) + Decimal("0.7" if part > Fraction(1, 2) else "0.2")
                    d = d if whole >= 0 else -d
                    row("divide_rounded", [x, y, mode], int(d.quantize(Decimal(1), rounding=rule)))


def formats() -> None:
    """Write fixed and scientific text of the exact value."""
    for x in [*VALUES, -2.675, -0.004]:
        for kept in (0, 1, 2, 5):
            for mode, rule in MODES.items():
                fixed = Decimal(x).quantize(Decimal(1).scaleb(-kept), rounding=rule)
                row("format_fixed", [x, kept, mode, "exact"], f"{fixed:f}")
                if x:
                    with decimal.localcontext(prec=kept + 1, rounding=rule):
                        cut = +Decimal(x)
                    shown = f"{cut:.{kept}e}".replace("e+", "e")
                    row("format_scientific", [x, kept, mode, "exact"], shown)


GROUPS = (places, figures, multiples, integers, formats)


def main() -> None:
    """Make every group of rows and write the two files."""
    for group in GROUPS:
        group()
    made_with = f"Python {platform.python_version()}"
    head = [
        f"# generator: tools/oracle/gen_fixtures.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    lines = ["# sha256, data rows, file"]
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    (OUT.parent / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
