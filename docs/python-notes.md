# Python source package: notes of the pilot

This is the pilot for many libraries. Repeat these steps for the next one.

1. `tools/python/build_sdist.sh OUT` copies the Python folder, the Rust sources, both Cargo files, the lock file,
   `vendor/` when it exists, `.cargo/config.toml`, the licences and the fixtures. It adds a root `pyproject.toml`
   (made from `python/pyproject.toml` with `package-dir`), `setup.py` (from `tools/python/sdist_setup.py`) and
   `MANIFEST.in`. Same input gives the same bytes: sorted names, time 0, owner 0, `gzip -n`.
2. `setup.py` runs `cargo build --release --locked --offline --jobs 2` in `build_py`, copies the library to
   `pyrmathrounding/_lib`, and tags the wheel `py3-none-<platform>`. Setuptools and the standard library only.
3. `tools/python/sdist_install_check.sh` extracts and installs the file in a venv with an empty `CARGO_HOME`,
   `--no-index --no-build-isolation`, then runs the replay of the installed package.
4. The replay reads `tests/fixtures` and `tests/sverif/generated`: both must be in the archive.
5. The workflow job `sdist` runs on three systems. Only Linux uploads `wheels-sdist` (one name, one upload).
   The publish job `needs: [platform-wheels, sdist, pyodide]` and downloads `wheels-*`, so it takes the file.
6. Scripts are called with `bash`, so the file mode does not matter. Tests: `tests/python_sdist.rs`,
   `tests/shared_workflows.rs`.
7. This crate has no dependency, so no `vendor/`. A crate with dependencies needs `cargo vendor` and a source
   replacement in `.cargo/config.toml` before this works offline.
8. Pyodide (browser): the job `pyodide` runs cibuildwheel 4.4.0 (`--platform pyodide`, build
   `cp314-pyodide_wasm32`; Pyodide 314.0.8, Emscripten 5.0.3, Rust 1.93.0) on the source package. With
   `PYODIDE=1`, `setup.py` builds the C library for `wasm32-unknown-emscripten` as a side module
   (`RUSTFLAGS` in `[tool.cibuildwheel.pyodide]`) and copies it to `_lib/libricemath_rounding_capi.so`.
   `_lib.py` maps `sys.platform == "emscripten"` to that name. The replay runs in Pyodide; only the thread test
   is skipped (`needs_threads`). The wheel must stay under 5 MB. The GitHub run is still to do: it cannot run offline.
