# Changelog

## Unreleased
<!-- parts -->
- Add a `pyodide` job to `wheels.yml`: a wheel for Python in the browser (Pyodide), built with cibuildwheel 4.4.0 and listed in the `needs` of the publish job. The job passed on GitHub on 2026-12-29 (run 52680353704).
- The job `pyodide` installs setuptools 82.0.1 and wheel 0.46.3 before it makes the source package, because the runner's Python 3.12 has no setuptools.


- The Python source package is made once on Linux and installed on Linux, Linux ARM, macOS and Windows (job `sdist-install`) before the publish step. `build_sdist.sh` stops with a clear text when setuptools is missing. The `python-pure` README uses full links.
- Add `python-pure/`, the package `pyrmathrounding-pure` (import `pyrmathrounding_pure`): the same functions and results as `pyrmathrounding` in Python source only, with `int`, `Fraction` and `Decimal` inputs, `benches/python_pure.py`, a gate step, the workflow `python-pure.yml` and `docs/python-notes.md`.
- The Python source package holds `PKG-INFO` (made by the build backend), so `twine check --strict` accepts it.

- The Python package now has a source package (`pyrmathrounding-<version>.tar.gz`) that builds offline with `cargo`; the release publishes it with the wheels. See "Build it yourself" in `python/README.md`.

- Build a path-dependent crate for `thumbv7em-none-eabihf` with `default-features = false`.

- Add pages for Kotlin, PHP, Swift and Visual Basic (packages in preparation), their Languages links and four gate steps that run each `gate.sh` when it exists.

- The C shared library now names itself by its file name, not by the build folder. A program that links with it on macOS or Linux starts on another machine. The release archives check this name.

- The JavaScript examples on the npm page now run as written after `npm install @ricemath/rounding`: they import from `@ricemath/rounding` and read the wasm file from the installed package. `wasm/tests/npm_page.mjs` in the gate checks each example.

- Add the language line, the footer and release notes to each user page, a page for the languages under construction, `tools/check_pages.py` and its gate step. `tests/user_pages.rs` checks that a page without the footer fails.

- Test the unpacked crate package in the gate and on each platform job. The package leaves out `tests/c_archives.rs`, `tests/release_files.rs`, `tests/shared_workflows.rs` and `tests/bibliography/`, which read repository files; the gate still runs them.

- Fix the platform tests. The Alpine job turns off glob expansion only while it splits the extra flags, so it finds the `.crate` file. The emulated jobs register QEMU with `tonistiigi/binfmt` before the tests, and the s390x and powerpc64le jobs check that the emulator is version 8 or later. `tests/platform_test_script.rs` checks both.

- Add `tools/check_language_functions.py` and `docs/language-coverage.md`: the gate fails when a language folder lacks a function of the C header and has no listed reason.

- Add one `spec/<function>.yaml` for each public function, `tools/check_specs.py` and `docs/validation-report.json`, which the gate makes again with `examples/validation_report.rs`.

- Keep the wheel and test workflows in this repository: `wheels.yml` and `release-ci.yml` call `platform-wheels.yml` and `platform-tests.yml` here. A test checks each `uses:` line.
- Publish the Python package to PyPI from the tag `py-v*`, with the job `publish` in `wheels.yml`.

## 0.1.0 - 2026-12-24

- Add the C archives workflow for six platforms, with one `SHA256SUMS` file per release.

- Add the Java 22 binding, all C exports, fixture replay and the Java user page.

- Add the C# binding in `csharp/` (assembly `RiceMath.Rounding`, .NET 10), with fixture replay and the C# user page.

- Add the NuGet package `RiceMath.Rounding` with the C library for five platforms. `csharp/pack.sh` builds, checks and replays the fixtures against it, and `nuget.yml` builds and tests it without publishing.

- Add the Fortran module in `fortran/`, with fixture tests and C error statuses.

- Add the COBOL binding in `cobol/` for GnuCOBOL, with copybooks, fixture replay, error tests and the COBOL user page.

- Include the C library from `_lib/` in Python wheels. Test the installed wheel.

- Add the Python package `pyrmathrounding` in `python/` over the C library.

- Add the wasm package in `wasm/` for JavaScript and TypeScript.

- Add the C library, generated header, fixture replay and C99 smoke test.

- Add `write_fixed` and `write_scientific`.

- Add `round_to_multiple` and `divide_rounded`.

- Add `round_significant` for both float sizes and readings.

- Seed: `round_decimals`, types `Mode` and `Reading`, the error type, the fixtures and the gate.
