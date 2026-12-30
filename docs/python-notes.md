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

---

# Python source package: notes of the pilot

This is the pilot for many libraries. Repeat these steps for the next one.

1. `tools/python/build_sdist.sh OUT` copies the Python folder, the Rust sources, both Cargo files, the lock file,
   `vendor/` when it exists, `.cargo/config.toml`, the licences and the fixtures. It adds a root `pyproject.toml`
   (made from `python/pyproject.toml` with `package-dir`), `setup.py` (from `tools/python/sdist_setup.py`) and
   `MANIFEST.in`. Same input gives the same bytes: sorted names, time 0, owner 0, `gzip -n`.
2. `setup.py` runs `cargo build --release --locked --offline --jobs 2` in `build_py`, copies the library to
   `pyrmathrounding/_lib`, and tags the wheel `py3-none-<platform>`. Setuptools and the standard library only.
3. `build_sdist.sh` also adds `PKG-INFO` at the top of the archive. The build backend makes it
   (`setuptools.build_meta.prepare_metadata_for_build_wheel` in the staged folder), so it has the same content as
   the `METADATA` of the wheel. PyPI and `twine check` refuse a source package without it.
   The egg-info folder that the backend writes is removed before the archive is made.
4. `tools/python/sdist_install_check.sh` extracts and installs the file in a venv with an empty `CARGO_HOME`,
   `--no-index --no-build-isolation`, then compares `PKG-INFO` with the installed `METADATA` (name, version,
   summary, licence, Python version), and then runs the replay of the installed package.
5. The workflow job `sdist` runs `twine check --strict` (twine pinned to 6.1.0) before the upload.
6. The replay reads `tests/fixtures` and `tests/sverif/generated`: both must be in the archive.
7. The source package is made on Linux only: the job `sdist` installs setuptools, runs `build_sdist.sh` once,
   checks it with twine and uploads `wheels-sdist` (one name, one upload). The job `sdist-install` then installs
   that same file on Linux (x86-64 and ARM64), macOS and Windows; each system installs the same file, it is not
   made again. The job `pyodide` downloads the same `wheels-sdist` file and builds from it; it does not make a
   second one. The publish job `needs: [platform-wheels, sdist, sdist-install, pyodide]` and downloads `wheels-*`.
   `build_sdist.sh` stops with a clear text when setuptools is missing.
8. Scripts are called with `bash`, so the file mode does not matter. Tests: `tests/python_sdist.rs`,
   `tests/shared_workflows.rs`.
9. This crate has no dependency, so no `vendor/`. A crate with dependencies needs `cargo vendor` and a source
   replacement in `.cargo/config.toml` before this works offline.
10. Pyodide (browser): the job `pyodide` runs cibuildwheel 4.4.0 (`--platform pyodide`, build
   `cp314-pyodide_wasm32`; Pyodide 314.0.8, Emscripten 5.0.3, Rust 1.93.0) on the source package. With
   `PYODIDE=1`, `setup.py` builds the C library for `wasm32-unknown-emscripten` as a side module
   (`RUSTFLAGS` in `[tool.cibuildwheel.pyodide]`) and copies it to `_lib/libricemath_rounding_capi.so`.
   `_lib.py` maps `sys.platform == "emscripten"` to that name. The replay runs in Pyodide; only the thread test
   is skipped (`needs_threads`). The wheel must stay under 5 MB. The job passed on GitHub on 2026-12-29 (run 52680353704): the wheel
   `pyrmathrounding-0.1.0-py3-none-pyemscripten_2026_0_wasm32.whl` has 72310 bytes; in the Pyodide test environment
   6 tests ran, 5 passed and the thread test was skipped. The job `sdist` installs setuptools 82.0.1 and wheel 0.46.3 before
   `build_sdist.sh` (run 52679955922 failed without them: the runner's Python 3.12 has no setuptools). The job
   `pyodide` installs the same pair too, and it does not run `build_sdist.sh`.
