Continue the C number forms implementation without changing the task plan.
Reproduce the retained C example and Java coverage failures with focused checks.
Fix the affected documentation and coverage rules, preserving existing public functions.
Run focused tests and lint checks; reserve the whole gate for merge tests.
The C example selector is already fixed; Java coverage still rejects the new ratio and integer exports.
Added a focused Java coverage regression; the first mw-test call selected zero tests, so switched to --test.
Java now accepts only explicitly documented unsupported exports; the existing wrappers still require page entries.
Focused test launcher selection rewrote Cargo arguments; retrying with --full and explicit test files.
C documentation and Java coverage tests pass in 2.49 seconds. Added negative checks for both exclusions and the plain method page entry.
All 26 focused C tests pass, including fixtures, forms, pointer contracts and Java exclusion negative cases. Lint checks are running.
Workspace clippy with -D warnings, formatting, lint standard self-test, Ruff and generator checks all pass. No new lint exceptions.
Final: all 34 focused tests pass through mw-test; C fixtures and public contracts remain unchanged. Required lints and generator checks pass.
Java exclusions and regression checks are complete. The whole gate was not run, as required; merge tests must confirm GATE GREEN.
