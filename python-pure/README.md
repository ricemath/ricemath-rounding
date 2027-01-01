# pyrmathrounding-pure

Decimal rounding of floats with a stated rule, in Python source only. It has the same functions and the same results as
[`pyrmathrounding`](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md). It needs Python 3.10 or later. It uses the standard library only.
The package has no compiled file, no `ctypes`, no `cffi`, no `subprocess` and no download.
The wheel has the tag `py3-none-any`. A source package is also published.

Measured values are not useful here: rounding has no propagation rule in this library.

## When to select it

- Select `pyrmathrounding-pure` when a rule does not permit compiled code in a package, for example in a bank,
  when no wheel for your platform exists, or when you need `int`, `Fraction` or `Decimal` in and out.
- Select `pyrmathrounding` when you want the Rust library itself, the same code as the other languages of this
  repository. It takes floats and integers only.

A program changes only its import line: `import pyrmathrounding_pure as pyrmathrounding`.

Times for 100,000 calls (made by `benches/python_pure.py`, Python 3.14, one core):

| Call | `pyrmathrounding` (s) | `pyrmathrounding-pure` (s) |
| --- | --- | --- |
| `round_decimals(2.675, 2, 'half_even', 'exact')` | 1.11 | 0.34 |
| `round_decimals(2.675, 2, 'half_even', 'shortest')` | 0.49 | 0.42 |
| `round_significant(1234.5678, 3, 'half_up', 'exact')` | 0.99 | 0.40 |
| `round_to_multiple(7.3, 0.5, 'half_even', 'exact')` | 2.20 | 0.53 |
| `write_fixed(2.675, 2, 'half_up', 'exact')` | 1.96 | 0.51 |
| `divide_rounded(12345, 7, 'half_even')` | 0.43 | 0.22 |

The call overhead of `ctypes` is large for one small call, so the pure package is not slower here. Run the script on your machine to get your own numbers.

## Exact types

Each function also takes `int`, `fractions.Fraction` and `decimal.Decimal` for `x` and `step`. The result has the same
type, with no rounding other than the requested one. For these types the reading is always the exact value.
`bool`, NaN and infinite `Decimal` are rejected. The `_f32` forms take floats only (an `int` is read as a float).

## Batch calls

`round_decimals_batch`, `round_significant_batch`, and `round_to_multiple_batch`
take one input buffer per numeric column and write to a caller's double buffer.
They have the same signatures as the native package. See the
[buffer and error rules](../docs/benchmarks.md#python-contract).
The pure package calls its scalar function for each row. It uses no C library.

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
