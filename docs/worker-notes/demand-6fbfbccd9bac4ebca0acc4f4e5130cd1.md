I will check the plan and permitted sources before changing binding tests.
I will replay the existing fresh-point TSV by path in each requested binding.
I will check errors and C buffer capacities, then run the focused tests and gate.
I will keep production code and generated fixture data unchanged.
The existing replay tests use the main fixtures only. The C contract leaves needed unchanged on a short buffer; I will preserve that contract and check the queried size plus all four capacities.
Python fresh-point and input-error tests are written. The first run needs the C library built. Go pure and cgo tests now read the TSV by path; wasm replay now checks fresh points with signed-zero-sensitive equality.
Python focused tests pass in 0.112 s. C strict compilation passes; its first replay found integer overflow rows, so I added explicit overflow-kind and function-name checks to C and Go replay tests.
All five fresh-point replays pass: C 5810 rows, Python two focused tests, Go pure 0.046 s, Go cgo 0.073 s, and wasm 5810 rows. The full gate is running. Short-buffer needed output remains a contract difference from criterion 2.
The first gate stopped at C lint. I split replay helpers to meet the complexity limit and compare float bits through integer copies. Clang-tidy now passes. Python lint and mypy pass; Go lint requested switch dispatch, which is fixed.
Go lint passes with no issues. I fixed the Python error-case type annotation and C cppcheck findings. Capacity tests now use SIZE_MAX as the needed sentinel, so they prove that short writes preserve it instead of masking this contract detail.
C lint, Python lint, mypy, and Go lint fixes are complete. The gate is running again with a writable lint cache outside the repository. No production code or fixture value has changed.
The gate passed C lint and sanitizer replay, Python replay, wheel checks, ruff, and mypy. It is running the remaining language checks. The passing C sentinel assertion at capi/tests/smoke.c:68 records the criterion 2 mismatch.
- 2026-12-27T00:01:43Z launcher: no commit for 60 s; 488 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-6fbfbccd9bac4ebca0acc4f4e5130cd1.md, go/cgo/sverif_test.go, go/sverif_test.go, python/tests/test_replay.py, wasm/tests/replay.mjs.
The full gate is being monitored. The focused binding checks passed; production code and generated data remain unchanged.
The full gate is being monitored. The focused binding checks passed; production code and generated data remain unchanged.
The full gate is being monitored. The focused binding checks passed; production code and generated data remain unchanged.
The gate reached Go after the C, Python, Java, C#, R, other bindings, Rust, and Excel checks. Staticcheck then failed because its default cache is read-only. I will rerun with XDG_CACHE_HOME under /tmp; no gate change is needed.
The gate rerun uses writable temporary caches. I am waiting for all language checks to finish; no test or production change is pending.
The gate rerun uses writable temporary caches. I am waiting for all language checks to finish; no test or production change is pending.
The gate rerun uses writable temporary caches. I am waiting for all language checks to finish; no test or production change is pending.
The gate rerun uses writable temporary caches. I am waiting for all language checks to finish; no test or production change is pending.
The gate rerun uses writable temporary caches. I am waiting for all language checks to finish; no test or production change is pending.
The gate rerun uses writable temporary caches. I am waiting for all language checks to finish; no test or production change is pending.
The gate rerun uses writable temporary caches. I am waiting for all language checks to finish; no test or production change is pending.
Final: XDG_CACHE_HOME=/tmp/rounding-binding-cache GOLANGCI_LINT_CACHE=/tmp/rounding-binding-golangci tools/gate.sh exited 0; its last line was GATE GREEN. All requested replay and error tests are written and pass. Criterion 2 differs from the existing C contract: a null-buffer query sets needed, but short writes leave it unchanged (capi/tests/smoke.c:68). Buffer bounds pass at all four capacities. Production code and TSV data are unchanged.
