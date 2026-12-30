# pyrmathrounding-pure

Decimal rounding of floats with a stated rule, in Python source only. It has the same functions and the same results as
[`pyrmathrounding`](../python/README.md). It needs Python 3.10 or later. It uses the standard library only.
The package has no compiled file, no `ctypes`, no `cffi`, no `subprocess` and no download.
The wheel has the tag `py3-none-any`. A source package is also published.

Measured values are not useful here: rounding has no propagation rule in this library.

## When to select it

- Select `pyrmathrounding-pure` when a rule does not permit compiled code in a package, for example in a bank,
  or when no wheel for your platform exists.
- Select `pyrmathrounding` when speed matters. It calls the Rust library and is faster.

A program changes only its import line: `import pyrmathrounding_pure as pyrmathrounding`.

Times for 100,000 calls (made by `benches/python_pure.py`, Python 3.14, one core):

TIMES

## Exact types

Each function also takes `int`, `fractions.Fraction` and `decimal.Decimal` for `x` and `step`. The result has the same
type, with no rounding other than the requested one. For these types the reading is always the exact value.
`bool`, NaN and infinite `Decimal` are rejected. The `_f32` forms take floats only (an `int` is read as a float).

## Install

```text
pip install pyrmathrounding-pure
```

## Example

```python
from fractions import Fraction

from pyrmathrounding_pure import round_decimals, round_to_multiple, write_fixed

print(round_decimals(2.5, 0, "half_even", "exact"))
print(write_fixed(2.675, 2, "half_up", "shortest"))
print(round_to_multiple(Fraction(7, 3), Fraction(1, 2)))
```

```text
2.0
2.68
5/2
```
