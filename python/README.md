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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
