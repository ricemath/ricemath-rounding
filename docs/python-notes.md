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
7. The workflow job `sdist` runs on three systems. Only Linux uploads `wheels-sdist` (one name, one upload).
   The publish job `needs: [platform-wheels, sdist]` and downloads `wheels-*`, so it takes the file.
8. Scripts are called with `bash`, so the file mode does not matter. Tests: `tests/python_sdist.rs`,
   `tests/shared_workflows.rs`.
9. This crate has no dependency, so no `vendor/`. A crate with dependencies needs `cargo vendor` and a source
   replacement in `.cargo/config.toml` before this works offline.
