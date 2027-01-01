I will read the plan and binding rules, then check Python number forms.
I will use the number forms table and existing C forms as the binding contract.
I will add generator coverage and focused tests before checking lint.
The whole gate is reserved for merge tests by the run instructions.
The table and C header are present. Only multiple rounding has ratio and integer forms; I added failing coverage and boundary tests first.
Generated scalar entry points and shared dispatch are written. The C build passed. mw-test selected the Python test as a Cargo filter and collected zero tests; I am checking direct unittest execution and lint next.
All six new number-form tests pass in direct unittest execution. The type check passes. I am making the generated output lint-clean and checking package consumers and assistant descriptions.
The generated API keeps all existing public names. Integer and Fraction forms use type dispatch. Ruff, mypy, language coverage and assistant checks pass; I added no-import and rounded-ratio contract checks.
Fixture replay passes (6 tests), wheel backend and loader tests pass (one optional frontend skip), and Python-pure API compatibility passes. Cargo fmt, workspace Clippy and lint standard v1 pass. mw-test still collects no tests with the configured Cargo filter.
The implementation and compatibility checks pass. I moved Number types before the release notes and added result-ratio overflow coverage. The whole gate remains reserved for merge tests.
All 8 number-form tests now pass in under one second, including the corrected 64-bit ratio overflow boundary. Type hints exclude Fraction where the table has no ratio form. The new gate part runs generator freshness and the focused Python tests.
Complete: generated same-name dispatch, type hints, table coverage, boundary tests, page and gate part are written. Focused tests and required lints pass; fixture files are unchanged. Full GATE GREEN verification is left to merge tests as instructed. mw-test routes Python files through Cargo and cannot run this unittest selection.
