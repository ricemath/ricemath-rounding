# pyrmathrounding

Languages: [Rust](../README.md) · [C](../docs/c-api.md) · [Python](README.md) · [JavaScript](../wasm/js/README.md) · [R](../r/README.md) · [Fortran](../fortran/README.md) · [COBOL](../cobol/README.md) · [Java](../java/README.md) · [C# and .NET](../csharp/README.md)

Decimal rounding of floats with a stated rule. It is a Python package over the C library of
`ricemath-rounding`. It has no dependency. It needs Python 3.10 or later. It is on PyPI.

## Install

Build the C library: `cargo build --release --manifest-path capi/Cargo.toml`. Then build the wheel
from `python/` with exactly one platform library file inside `pyrmathrounding/_lib/`.
Run `python -m build --wheel` from `python/`. The build uses that file as it is. The loader checks `_lib/` first. It then checks `RICEMATH_ROUNDING_LIB`, the package folder
and `target/release`. For a source test run, the package finds
`target/release`, or the path in `RICEMATH_ROUNDING_LIB`.

## Example

```python
from pyrmathrounding import round_decimals, write_fixed

print(round_decimals(2.5, 0, "half_even", "exact"))
print(write_fixed(2.675, 2, "half_up", "shortest"))
```

Output:

```text
2.0
2.68
```

## Errors

A bad call raises `RoundingError`, a `ValueError`. When a result does not fit, it raises
`RoundingOverflowError`, which is also an `OverflowError`. Read `e.kind` (input, length, overflow,
null or internal), `e.name` (the argument or function) and `e.reason`.

## Modes and readings

Modes: `half_even`, `half_up`, `half_down`, `up`, `down`, `ceiling`, `floor`.
Readings: `exact` (the exact binary value) or `shortest` (the shortest decimal text).

## Functions

Each function except `divide_rounded` has an `_f32` form for 32-bit floats.

- `round_decimals(x, decimals, mode, reading)`: round to a number of decimal places.
- `round_significant(x, figures, mode, reading)`: round to significant figures.
- `round_to_multiple(x, step, mode, reading)`: round to a multiple of `step`.
- `divide_rounded(a, b, mode)`: integer division with a rounding mode. Returns `int`.
- `write_fixed(x, decimals, mode, reading)`: fixed decimal text. Returns `str`.
- `write_scientific(x, decimals, mode, reading)`: scientific decimal text. Returns `str`.

The crate has no `next_...` function, so the package has no iterator function.
