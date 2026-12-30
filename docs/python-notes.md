# Notes: a pure Python package of a library (pilot: rounding)

Why: some companies do not permit compiled code in a Python package. They need Python source only.
These notes tell how to repeat the work for another library.

## Steps

1. Make `python-pure/` with the package `<name>-pure` and the import name `<name>_pure`. Use setuptools,
   `dependencies = []`, no `package-data` for a library file. The wheel then has the tag `py3-none-any`.
2. Port the method of the Rust source, not the binding. Work on Python integers: keep a value as a ratio
   `num / den` and divide with `divmod`. One helper (`divide`) applies the mode to the quotient and the rest.
3. Build a float result from the ratio with the true division of two integers (it is correctly rounded).
   A 32-bit result needs its own rounding to 24 bits (`to_float`).
4. Do not use `round()` or `decimal` for a float. Use them only in a test, as a second opinion.
5. Copy the error classes and the error texts from the binding. A test compares the two files.
6. Take the shortest decimal text of a 64-bit float from `repr`. Write the search for the shortest text for 32-bit
   floats on integers, and test it against `repr` on 64-bit floats.
7. Add `int`, `Fraction` and `Decimal`: read each as a ratio, round, and build the same type back. A `Decimal`
   result is built from its digit tuple, so the context never rounds it.

## Tests

- Replay the fixture file, compare the bits (`struct.pack`), not `==` (it hides the sign of zero).
- A test reads the names, arguments and defaults of both packages with `ast`. It needs no C library.
- A test builds the wheel and the source package with `setuptools.build_meta` in a copy of the folder, then
  checks the tag, the file suffixes and that each import is standard library.
- The README example is run by a test and compared to its printed text.

## What we learned

- A call through `ctypes` costs more than the pure code for one small call. Measure before you promise speed
  (`benches/python_pure.py`).
- `str(int)` fails over 4300 digits. Use a helper that splits the integer.
- `Decimal.as_integer_ratio()` is exact and does not use the context.
- The build writes `build/` and `*.egg-info/` into the folder: build in a copy, and list them in `.gitignore`.
- The gate step and the workflow are small. The workflow file lists no step that the gate lacks.
- `repr` takes the even digit when two shortest texts are equally near; the Rust text takes the larger one. A
  differential run against the binding (60,000 calls) found this. Run such a run for each new library.
