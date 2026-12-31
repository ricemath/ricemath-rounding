Implement the number forms for decimals, figures, format and multiple.
Read the generator and plain functions before completing each manifest.
Keep existing signatures and fixtures unchanged. Exclude generated forms from plain API readers.
Run focused tests and lint checks. Whole-gate execution is reserved for merge tests.
Confirmed the new integer imports fail before generation. Read the rounding implementations; all need rounded ratio results, not algebraic formulas. Native generic functions already accept f32.
Generated formatter ratio forms do not compile: W has no retained generic declaration. Disabled write_fixed_ratio and write_scientific_ratio in their manifest as required; left the generator unchanged.
A second generator failure omits Reading imports for round_decimals and round_significant. Disabled those ratio forms with reasons. The multiple ratio form compiles; update API readers from generated declarations without a name list.
All four manifests pass the generator check. Fixed an integer inference error in the added comparison test. Run the rounding fixtures, API compatibility tests, generated tests and required lint commands.
Clippy, formatting, Ruff and lint-standard checks pass. The new manifest test must use --check, because --complete requires the forbidden joined manifest. Check the four module lists directly instead.
The new five-test suite and C fixture suite pass. The focused Go API and fixture checks pass in the Go module; the cgo package needs a release C archive and is outside this reader change. Regression and no-default-feature checks are running.
Finished: focused Rust regressions, generated ratio test, C fixtures, Go reader, guide tests and no-default-feature number forms pass. Formatting, workspace Clippy, Ruff, lint checks and self-test, bibliography, specifications, parts and language checks pass. The whole gate is reserved for merge tests. Four unsupported ratio forms remain disabled with generator-error reasons, as the task requires.
