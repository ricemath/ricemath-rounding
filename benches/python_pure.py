"""Time 100,000 calls of each Python package: ``python3 -I benches/python_pure.py``.

The package over the C library (``pyrmathrounding``) needs the built C library; when it is
missing, only the pure package is timed. Output: one line per function and package, in seconds.
"""

import importlib
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CALLS = 100_000
CASES = (
    ("round_decimals", (2.675, 2, "half_even", "exact")),
    ("round_decimals", (2.675, 2, "half_even", "shortest")),
    ("round_significant", (1234.5678, 3, "half_up", "exact")),
    ("round_to_multiple", (7.3, 0.5, "half_even", "exact")),
    ("write_fixed", (2.675, 2, "half_up", "exact")),
    ("divide_rounded", (12345, 7, "half_even")),
)


def timed(module: object, name: str, args: tuple[object, ...]) -> float:
    """Seconds for CALLS calls of one function."""
    function = getattr(module, name)
    start = time.perf_counter()
    for _ in range(CALLS):
        function(*args)
    return time.perf_counter() - start


def main() -> None:
    """Print one line per case."""
    sys.path.insert(0, str(ROOT / "python-pure"))
    sys.path.insert(0, str(ROOT / "python"))
    modules: list[tuple[str, object]] = [("pyrmathrounding-pure", importlib.import_module("pyrmathrounding_pure"))]
    try:
        modules.insert(0, ("pyrmathrounding", importlib.import_module("pyrmathrounding")))
    except (ImportError, OSError) as error:
        print(f"pyrmathrounding not timed: {error}")
    print(f"seconds for {CALLS} calls, Python {sys.version.split()[0]}")
    for name, args in CASES:
        label = f"{name}{args}"
        times = "  ".join(f"{pkg}: {timed(mod, name, args):6.2f}" for pkg, mod in modules)
        print(f"{label:60} {times}")


if __name__ == "__main__":
    main()
