Continue the C number forms implementation without changing the task plan.
Reproduce the retained C example and Java coverage failures with focused checks.
Fix the affected documentation and coverage rules, preserving existing public functions.
Run focused tests and lint checks; reserve the whole gate for merge tests.
The C example selector is already fixed; Java coverage still rejects the new ratio and integer exports.
Added a focused Java coverage regression; the first mw-test call selected zero tests, so switched to --test.
Java now accepts only explicitly documented unsupported exports; the existing wrappers still require page entries.
Focused test launcher selection rewrote Cargo arguments; retrying with --full and explicit test files.
