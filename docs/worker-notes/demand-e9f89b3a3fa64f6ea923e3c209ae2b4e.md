Implement the Blood gate and native package checks within the task scope.
Start with focused validator cases, then add the joined gate part.
Run Blood twice and the required repository checks without the full gate.
Added validator tests first; confirmed they fail before the validator exists. Implemented native checks and the fresh offline Blood runner.
Native validator tests pass. Added missing-tool cases for both have implementations and exposed gate part titles to scope selection.
First fresh Blood run passed: 21/21 executed tests, zero lint findings, 87616 compared rows, all three corruptions rejected.
- 2027-01-01T18:53:50Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: CHANGELOG.d/blood-gate-3.md, docs/worker-notes/demand-e9f89b3a3fa64f6ea923e3c209ae2b4e.md, tools/blood_gate.mjs, tools/blood_gate.test.mjs, tools/gate.d/90-blood.sh, tools/gate_scope.py.
Second fresh Blood run passed with the same 21 executed tests and 87616 compared rows. All name, page, fixture, bibliography and lint-rule checks passed.
Workspace run found environment prerequisites: archive tests used the output-shortening find shim, and SONAME tests need the release C ABI library. Rerun with raw system tools and build that prerequisite.
Crate package check passed with 278 tests. Blood scope selection keeps exactly one Blood step for Blood changes and excludes it for Perl changes. Corrected the stale 18-place note to the implemented Rust limit of 1100.
Workspace tests now pass after using raw system tools and building the release C ABI prerequisite. Validation report, full Python lint, all generator check modes and crate package tests pass. mw-test wrapper reports zero tests for Rust filters; direct cargo runs execute them.
Focused scope, API-name, parts and page importer tests pass. Added explicit rejection of any positive cached-test count. Full gate remains reserved for review; gen_pages has no check mode and protected pages were not rewritten.
All language lint checks passed, as did final Node enforcement tests (5 tests, under one second). Work is complete. The full gate is unrun by instruction; gen_pages has no check mode. No new compiler fault or port omission was found.
