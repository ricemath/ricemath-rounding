"""Write tests/sverif/generated/fresh_points.tsv: oracle points that are not in tests/fixtures/.

Run: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--date YYYY-MM-DD]
The generator imports the oracle module tools/oracle/gen_fixtures.py (it is read, not changed).
Columns: function, type, x, param, mode, reading, oracle (17 significant digits, a text, an
integer, or `overflow`), upstream (a value or `-`).
No value is typed by hand: each oracle value comes from `decimal` or `fractions`, and each
normal f64 value is checked again with `mpmath`.
"""

import argparse
import datetime
import importlib.util
import math
import random
import sys
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

import mpmath

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"


def load_oracle():
    """Import the oracle module of the crate by its path."""
    path = ROOT / "tools" / "oracle" / "gen_fixtures.py"
    spec = importlib.util.spec_from_file_location("gen_fixtures", path)
    if spec is None or spec.loader is None:
        message = f"cannot load {path}"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


G = load_oracle()
MODES = G.MODES
F32_LIMIT = Decimal(2**128 - 2**103)
F64_LIMIT = Decimal(2**1024 - 2**970)


F32_MAX = 3.4028234663852886e38


def single(x):
    """Give the f32 nearest to `x` (inf above the limit; the oracle packer fails near the top)."""
    if math.isinf(x) or abs(Decimal(x)) >= F32_LIMIT:
        return math.copysign(math.inf, x)
    return math.copysign(F32_MAX, x) if abs(x) > F32_MAX else G.single(x)


def to_type(ty, d, sign):
    """Round an exact decimal once to the float type; give a float or inf."""
    if ty == "f64":
        return math.copysign(float(d) if abs(d) < F64_LIMIT else math.inf, sign)
    if abs(d) >= F32_LIMIT:
        return math.copysign(math.inf, sign)
    return math.copysign(G.nearest_single(d), sign)


def shortest(ty, x):
    """Give the shortest decimal text of `x` in its type."""
    if ty == "f64":
        return repr(x)
    return next(t for t in (f"{x:.{d}e}" for d in range(9)) if single(float(t)) == x)


def digits17(v):
    """Give 17 significant digits of a float, or `overflow`."""
    if math.isinf(v):
        return "overflow"
    if v == 0:
        return "-0.0" if math.copysign(1, v) < 0 else "0.0"
    return mpmath.nstr(mpmath.mpf(v), 17, min_fixed=1, max_fixed=0)


def reads(ty, x):
    """Give the two decimals of the readings: exact and shortest."""
    return Decimal(x), Decimal(shortest(ty, x))


def check_mpmath(ty, d, got):
    """Check a normal f64 result again with mpmath (round to nearest, 53 bits)."""
    if ty == "f64" and d != 0 and 1e-300 < abs(got) < 1e300:
        with mpmath.workprec(53):
            assert float(mpmath.mpf(str(d))) == got, (d, got)


def decimals_value(ty, x, places, rule, reading):
    """Oracle of round_decimals."""
    d = reads(ty, x)[reading]
    q = d.quantize(Decimal(1).scaleb(-places), rounding=rule)
    got = to_type(ty, q, x)
    check_mpmath(ty, q, got)
    return digits17(got)


def figures_value(ty, x, kept, rule, reading):
    """Oracle of round_significant."""
    d = reads(ty, x)[reading]
    with G.decimal.localcontext(prec=kept, rounding=rule):
        q = +d
    got = to_type(ty, q, x)
    check_mpmath(ty, q, got)
    return digits17(got)


def multiple_value(ty, x, step, rule, reading):
    """Oracle of round_to_multiple."""
    a, b = reads(ty, x)[reading], reads(ty, step)[reading]
    q = (a / b).quantize(Decimal(1), rounding=rule) * b
    got = to_type(ty, q, x)
    check_mpmath(ty, q, got)
    return digits17(got)


def divide_value(a, b, rule):
    """Oracle of divide_rounded: exact quotient with fractions, then one rounding."""
    whole = Fraction(a, b)
    down = abs(whole.numerator) // whole.denominator
    part = abs(whole) - down
    d = Decimal(down)
    if part == Fraction(1, 2):
        d += Decimal("0.5")
    elif part:
        d += Decimal("0.7") if part > Fraction(1, 2) else Decimal("0.2")
    d = d if whole >= 0 else -d
    value = int(d.quantize(Decimal(1), rounding=rule))
    return "overflow" if abs(value) > 2**63 - 1 and value > 0 else str(value)


def fixed_value(ty, x, kept, rule, reading):
    """Oracle of write_fixed."""
    d = reads(ty, x)[reading]
    return f"{d.quantize(Decimal(1).scaleb(-kept), rounding=rule):f}"


def scientific_value(ty, x, kept, rule, reading):
    """Oracle of write_scientific (x not zero)."""
    d = reads(ty, x)[reading]
    with G.decimal.localcontext(prec=kept + 1, rounding=rule):
        cut = +d
    return f"{cut:.{kept}e}".replace("e+", "e")


def inputs(rng, ty):
    """Draw the x values: main range, range ends and regime changes."""
    cast = (lambda v: v) if ty == "f64" else single
    top = 1.7976931348623157e308 if ty == "f64" else 3.4028234663852886e38
    tiny = 5e-324 if ty == "f64" else 1.401298464324817e-45
    main = [round(rng.uniform(-1, 1) * 10 ** rng.randint(-4, 6), rng.randint(0, 8)) for _ in range(2)]
    main += [rng.uniform(-1000, 1000) for _ in range(2)]
    ties = [rng.randint(1, 4000) / 16 * rng.choice((1, -1)), rng.randint(1, 999) / 8 + 0.5]
    shortest_ties = [rng.randint(100, 999) / 100 + 0.005, rng.randint(1, 99) / 1000 + 0.0005]
    carry = [9.5 * 10 ** rng.randint(-5, 5), 0.99995, 99.95]
    ends = [top / 3, -top, tiny * 7, tiny, 2.5e-320 if ty == "f64" else 4.2e-44]
    return [cast(v) for v in main + ties + shortest_ties + carry + ends]


def main():
    """Make the rows and write the file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--upstream-src", default=None)
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    opts = parser.parse_args()
    upstream = "none"
    if opts.upstream_src:
        print("SKIPPED: upstream source is not used, no upstream code exists", file=sys.stderr)
    rng = random.Random(20261226)
    rows = []
    cases = {}

    def add(fn, ty, x, param, name, reading, value):
        rows.append((fn, ty, x, param, name, reading, value))

    for ty in ("f64", "f32"):
        xs = inputs(rng, ty)
        for x in xs:
            pick = rng.sample(xs, 4)
            cases.setdefault(ty, []).append((x, pick))
        for x in xs:
            for places in (rng.randint(-6, -1), rng.randint(0, 3), rng.randint(4, 12)):
                if abs(x) > 1e300 or abs(x) > 3e38 and ty == "f32":
                    places = rng.choice((-300, -308, -38)) if ty == "f64" else -38
                if abs(x) < 1e-300 or (ty == "f32" and abs(x) < 1e-40):
                    places = 324 if ty == "f64" else 50
                emit_group(add, ty, x, places, rng)
    emit_ints(add, rng)
    emit_extra(add)
    fixture = fixture_keys()
    kept = [r for r in rows if key_of(r) not in fixture]
    head = (
        f"# generator: tools/sverif/fresh_points.py {opts.date} mpmath {mpmath.__version__} "
        f"upstream {upstream}"
    )
    cols = "function\ttype\tx\tparam\tmode\treading\toracle\tupstream"
    lines = [head, cols] + ["\t".join(r) + "\t-" for r in kept]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(kept)} rows ({len(rows) - len(kept)} dropped as fixture rows)")


def emit_group(add, ty, x, places, rng):
    """Add the rows of the five float functions for one x."""
    fx = repr(x)
    step = rng.choice((0.25, 0.05, 0.1, 3.0, 1e-5, 7e10)) if ty == "f64" else rng.choice((0.25, 0.5, 3.0))
    step = step if ty == "f64" else single(step)
    kept = rng.choice((1, 2, 3, 5, 9, 17))
    for name, rule in MODES.items():
        for ri, reading in enumerate(("exact", "shortest")):
            add("round_decimals", ty, fx, str(places), name, reading,
                decimals_value(ty, x, places, rule, ri))
            if x != 0:
                add("round_significant", ty, fx, str(kept), name, reading,
                    figures_value(ty, x, kept, rule, ri))
            if abs(x) < 1e30 and abs(x) > 1e-30:
                add("round_to_multiple", ty, fx, repr(step), name, reading,
                    multiple_value(ty, x, step, rule, ri))
        digits = abs(places) % 7
        if abs(x) < 1e30:
            add("write_fixed", ty, fx, str(digits), name, "exact",
                fixed_value(ty, x, digits, rule, 0))
            add("write_fixed", ty, fx, str(digits), name, "shortest",
                fixed_value(ty, x, digits, rule, 1))
        if x != 0:
            add("write_scientific", ty, fx, str(digits), name, "exact",
                scientific_value(ty, x, digits, rule, 0))
            add("write_scientific", ty, fx, str(digits), name, "shortest",
                scientific_value(ty, x, digits, rule, 1))


def shortest_is_tie(x):
    """Tell if two shortest f32 texts are equally near `x` (the choice is not defined)."""
    d = Decimal(x)
    n = len(Decimal(shortest("f32", x)).as_tuple().digits)
    with G.decimal.localcontext(prec=n, rounding=G.decimal.ROUND_HALF_UP):
        up = +d
    with G.decimal.localcontext(prec=n, rounding=G.decimal.ROUND_HALF_EVEN):
        even = +d
    return up != even and single(float(up)) == x and single(float(even)) == x


def emit_extra(add):
    """Add fresh rows so each float function has 300 or more rows per type and mode.

    A separate generator is used, so the rows above keep their values.
    """
    rng = random.Random(20261227)
    for ty in ("f64", "f32"):
        cast = (lambda v: v) if ty == "f64" else single
        for i in range(150):
            kind = i % 3
            if kind == 0:
                x = round(rng.uniform(-1, 1) * 10 ** rng.randint(-3, 6), rng.randint(0, 6))
            elif kind == 1:
                x = rng.randint(1, 20000) / 16 * rng.choice((1, -1))
            else:
                x = rng.uniform(-1000, 1000)
            x = cast(x)
            if x == 0:
                x = cast(0.5)
            if ty == "f32" and shortest_is_tie(x):
                continue
            emit_group(add, ty, x, rng.randint(-3, 8), rng)


def emit_ints(add, rng):
    """Add the rows of divide_rounded."""
    pairs = [(rng.randint(-10**6, 10**6), rng.choice((-7, -3, 2, 4, 10, 16, 1000))) for _ in range(3)]
    pairs += [(2**63 - 1, 2), (-(2**63), 3), (-(2**63), -1), (2**63 - 1, -1), (-(2**63), 1)]
    pairs += [(rng.randint(1, 99) * 2 + 1, 2) for _ in range(2)] + [(-25, 10), (35, -10), (5, 2)]
    for a, b in pairs:
        for name, rule in MODES.items():
            add("divide_rounded", "i64", str(a), str(b), name, "-", divide_value(a, b, rule))


def fixture_keys():
    """Give the keys of the rows of tests/fixtures/values.tsv, after rounding to the type."""
    keys = set()
    for line in (ROOT / "tests" / "fixtures" / "values.tsv").read_text().splitlines()[2:]:
        c = line.split("\t")
        a = c[1].split(";")
        if c[0] in ("round_decimals", "round_significant", "round_to_multiple"):
            ty = a[0]
            x = float(a[1])
            x = single(x) if ty == "f32" else x
            keys.add((c[0], ty, x, float(a[2]), a[3], a[4]))
        elif c[0] == "divide_rounded":
            keys.add((c[0], "i64", int(a[0]), int(a[1]), a[2], "-"))
        else:
            fn = "write_fixed" if c[0] == "format_fixed" else "write_scientific"
            keys.add((fn, "f64", float(a[0]), float(a[1]), a[2], a[3]))
    return keys


def key_of(r):
    """Give the key of one generated row, in the form of `fixture_keys`."""
    fn, ty, x, p, name, reading, _ = r
    if ty == "i64":
        return (fn, ty, int(x), int(p), name, reading)
    xv = float(x)
    return (fn, ty, single(xv) if ty == "f32" else xv, float(p), name, reading)


if __name__ == "__main__":
    main()
