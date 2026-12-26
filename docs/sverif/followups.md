KEY_TAIL: SVERIF-FIX-1-DOC-F32-RULE
TITLE: Rounding SVERIF fix 1: state the f32 rule in each public function doc
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (statement D6.4): no doc comment of round_decimals, round_significant, round_to_multiple, divide_rounded, write_fixed or write_scientific states which number type it computes in (owner decision D45: formulas with published f64 coefficients compute in f64 and round once; general algorithms use the caller's number type). Add one sentence to each doc comment. Add a locator to a citation in spec/*.yaml only when a source that PROVENANCE.md permits was read; do not invent a locator (D6.3). It may change src/decimals.rs, src/figures.rs, src/multiple.rs, src/format.rs and spec/*.yaml. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/decimals.rs, src/figures.rs, src/multiple.rs and src/format.rs, when the doc comment of each of the 6 public functions is read, then it has a sentence that states the number type of its work (test: `cargo test --offline --doc` passes).
2. Given the spec files, when `grep -c 'locator: "missing"' spec/*.yaml` runs, then each count is not higher than at the base and no locator is invented.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-2-PROPERTY-TESTS
TITLE: Rounding SVERIF fix 2: property and sample-size tests of the SKIPPED statements
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and F2 of docs/sverif/report.md. Add Rust tests to tests/sverif.rs for the D4 statements listed SKIPPED (D4.2, D4.3, D4.5, D4.6, D4.8, D4.12, D4.13, D4.15, D4.16, D4.17, D4.20, D4.21, and D4.4 for the 3 other float functions), for D3.14, D3.18, D3.24, D2.20, and raise the sample sizes of D2.1, D2.5, D2.14, D3.22 and D3.26 to the dod.md counts. Expected values come from an integer rule in the test or from tests/sverif/generated/fresh_points.tsv; if a test fails, mark it `#[ignore = "SVERIF F<n>: <one line>"]` and name the finding. Limits: tests only. Each new test runs in under 5 seconds. Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
2. Given the SKIPPED D4 statements, when the test names are read, then each statement id is named in a comment above its test.
3. Given D3.26, when the test runs, then at least 100000 random bit patterns are used for each type and no call panics.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-3-DOD-CORRECTIONS
TITLE: Rounding SVERIF fix 3: correct the two wrong statements of dod.md
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md. In docs/sverif/dod.md, D3.11 must say that Error has 4 variants (InvalidInput, Length, Overflow, Write), and D3.17 must use f32::MAX at -38 places in Up mode as its Overflow example (the old example gives f32::MAX, as the oracle shows). It may change docs/sverif/dod.md and docs/sverif/report.md only. Limits: documents only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D3.11 is read, then it names the 4 variants of src/error.rs.
2. Given docs/sverif/dod.md, when D3.17 is read, then its example is f32::MAX at -38 places in Up mode, and `overflow_when_the_result_is_not_finite` in tests/sverif.rs passes.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-4-BINDING-CHECKS
TITLE: Rounding SVERIF fix 4: run the D5 binding checks that were SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (statements D5.2 to D5.13, D5.15 to D5.18, D5.20, D5.22 to D5.26, D5.29). Replay tests/sverif/generated/fresh_points.tsv in the C, Go pure, Go cgo, Python and wasm tests of the surfaces on the base, and check the error kinds and the buffer cases (capacity 0, 1, needed-1, needed). It may change capi/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/ and wasm/tests/. Read the tsv by path; do not copy it. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points tsv, when each binding test runs, then the f64 and f32 results equal the oracle bit for bit and the write_* text equals the oracle text.
2. Given a write_* call in C with capacity 0, 1, needed-1 and needed, when it runs, then it sets `needed` and writes nothing past `capacity`.
3. Given the Rust error cases of D3.1 to D3.8, when the same calls go through each binding, then each gives the same kind and argument name.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.
