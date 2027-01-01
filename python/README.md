# pyrmathrounding

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)







Decimal rounding of floats with a stated rule. It is a Python package over the C library of
`ricemath-rounding`. It has no dependency. It needs Python 3.10 or later. It is on PyPI.

A variant in Python source only, with no compiled file, is [`pyrmathrounding-pure`](https://github.com/ricemath/ricemath-rounding/blob/main/python-pure/README.md). It has the same functions.

## Install

Install the release from PyPI:

```text
pip install pyrmathrounding
```

The release on PyPI can have fewer functions than this page.

### Pyodide and JupyterLite

In the browser, install the Pyodide wheel with micropip:

```python
import micropip
await micropip.install("pyrmathrounding")

from pyrmathrounding import round_decimals
print(round_decimals(2.5, 0, "half_even", "exact"))
```

### Build from the source

Run these steps in this order, from the root of a fresh clone of this repository.

1. Build the C library:

   ```text
   cargo build --release --manifest-path capi/Cargo.toml
   ```

2. Copy the library into the package. The library is not in git. Use the file for your platform:
   `libricemath_rounding_capi.so` on Linux, `libricemath_rounding_capi.dylib` on macOS, or
   `ricemath_rounding_capi.dll` on Windows. This example uses Linux:

   ```text
   mkdir -p python/pyrmathrounding/_lib
   cp target/release/libricemath_rounding_capi.so python/pyrmathrounding/_lib/
   ```

3. Build the wheel from `python/`. The build needs the `build` package:

   ```text
   cd python
   python -m pip install build
   python -m build --wheel
   ```

The build uses the one library file in `pyrmathrounding/_lib/` as it is. The loader checks `_lib/` first. It then checks `RICEMATH_ROUNDING_LIB`, the package folder
and `target/release`. For a source test run, the package finds
`target/release`, or the path in `RICEMATH_ROUNDING_LIB`.

## Build it yourself

Some sites install only what they build from source, on machines without the internet. Each release has a
source package. It holds the Python code, the Rust source of the C library, `Cargo.lock` and the test fixtures.
It holds no built library. You need Python 3.10 or newer, `setuptools` and Rust 1.85 or newer (`cargo`).

```sh
bash tools/python/build_sdist.sh dist                      # in the repository: make the source package
export CARGO_NET_OFFLINE=true
python -m pip install --no-index --no-build-isolation dist/pyrmathrounding-*.tar.gz
bash tools/python/sdist_install_check.sh                    # proof: empty CARGO_HOME, no network, replay
```

The build runs `cargo build --release --locked --offline` with at most 2 jobs. The wheel gets the platform tag
of your machine (`py3-none-<platform>`). Without `cargo`, or with an older Rust, the install stops with one text.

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

## Number types

Python `float` arguments use the plain form. Their results keep the same bits.
An integer must fit in a float without rounding when a float argument is beside it.
The integer `2**53 + 1` is refused by a rounded ratio form.
`bool` is refused in each number form.

```python
from fractions import Fraction
from pyrmathrounding import round_to_multiple, round_to_multiple_f32

print(round_to_multiple(7.5, 0.5))             # 7.5 (float)
print(round_to_multiple_f32(7.5, 0.5))         # 7.5 (float, 32-bit calculation)
print(round_to_multiple(7, 2))                # 8 (Fraction)
print(round_to_multiple(Fraction(15, 2), Fraction(1, 2)))  # 15/2 (Fraction)
```

If the caller has imported numpy, all real arguments of type `numpy.float32`
select the f32 form. For example, `round_to_multiple(np.float32(7.5), np.float32(0.5))`
gives `7.5`. The package does not import numpy. Mixed float32 and other real types
are refused. The existing `_f32` names also accept Python floats. A finite input
above the range of f32 is refused.

Integer and Fraction arguments together select the ratio form when it exists.
The Python function keeps the same name. The C ratio fields must
fit signed 64-bit integers. The ratio form rounds each input once to f64, then
returns the exact Fraction of the rounded float result. It is a rounded ratio
form, not exact arithmetic on the input fractions. A result whose ratio does
not fit the C fields is an overflow error. A zero denominator is refused by
`Fraction` before the function call. A zero step is an input error.
A Python float beside a Fraction selects the plain form.

`round_decimals`, `round_significant`, `write_fixed` and `write_scientific`
have no ratio or integer form in `docs/number-forms.tsv`. Their C entry points
accept only floating point real inputs. They accept exactly
representable integers through the plain form and refuse Fraction inputs.
`divide_rounded` takes only signed 64-bit integers. It has no real number forms.
There are no list, structure or array inputs in this binding.


## Release notes

Version 0.1.0 adds all the C functions as Python functions, with both float sizes and exact integer division.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
