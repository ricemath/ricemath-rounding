Continue the uncertainty forms and resolve the retained review findings.
Check the README against the assigned base and preserve the number form index.
Check the Go coverage rules and document deferred forms with focused tests.
Run focused checks only; the full gate belongs to merge tests.
The README lost the base source-build paragraph. The Go coverage test has no uncertainty deferral path; add a strict documented path and test invalid entries.
Restored the README base text. Added the Go deferral table and validation tests. Registry, bibliography, number forms and lint checks pass. The test wrapper treated initial file arguments as filters and collected no tests; determine its focused command syntax next.
The focused Rust checks pass: uncertainty (6), number forms (6), API names (2), and user pages (2). Using mw-test --full preserves the explicit file selection. Go runs directly because the wrapper dispatches this project to Cargo.
Go coverage and invalid-deferral tests pass with the race detector. The page generator ignores --check and rewrites pages; removed its extra blank lines and duplicate footers against the assigned base. Keep only task changes.
Clippy passes for the library and uncertainty tests. The README now preserves the base installation and number form index, with one added line listing the three measured forms. Finish removing unrelated generator changes, then repeat affected checks.
The git shim truncates captured show output. Used the read-only system git executable to recover full page content from the assigned base. All unrelated page rewrites are removed; retain only the uncertainty documentation and README function list.
The page diff now contains only the original uncertainty additions. Slope unit tests (3), bibliography, registry wording, exact-number, specification and language coverage checks pass. Staticcheck needs a writable cache; use task-local build output and rerun.
Final checks pass: focused Rust tests, 179 verification tests, 3 slope tests, 3 uncertainty doctests, Go race coverage tests, vet, staticcheck, golangci-lint, formatting, bibliography, registry wording and number forms. Moved the local lint cache under root target/. No full gate was run, as required for this session. Work is complete for merge tests.
