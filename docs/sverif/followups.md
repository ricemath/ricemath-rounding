KEY_TAIL: SVERIF-FIX-R2-1-ORACLE-SAMPLE-COUNTS
TITLE: Rounding SVERIF recheck fix 1: complete fresh oracle sample counts
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md remains open. Complete the fresh oracle sample sizes for D2.2, D2.7, D2.11, D2.16 and D2.18. Keep every existing sample and exclude fixture argument rows. Add count assertions by function, type and mode. Compute every expected value with the oracle, never with the crate. Ignored tests to turn on: none; F5 belongs to the statement correction row.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs.
Limits: tests only. Do not change tools/oracle/, tests/fixtures/ or tests/common/. Each new test takes less than 5 seconds. Add no dependency.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh generated rows, when their counts are checked in tests/sverif.rs, then every named float function has at least 300 fresh points per mode and type, with both readings present.
2. Given the generated rows, when the fresh replay tests and fresh_points_are_not_fixture_rows in tests/sverif.rs run, then all expected values match and no argument row is copied from fixtures.
3. Given the head, when tools/gate.sh runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-2-STATEMENT-CORRECTIONS
TITLE: Rounding SVERIF recheck fix 2: correct false verification statements
SIZE: m
DEPENDS_ON: none
TEXT: Findings F3 and F5 of docs/sverif/report.md. Correct D3.11 so it lists the four Error variants but requires public-call witnesses only for reachable cases. State that Rust and Go both define Length and no current rounding call creates it; correct D5.17. Correct D5.8 to the 19 compiled rm_ exports. Correct the D4.17 scale law and state the decimal and representability conditions under which it holds. Check the corrected law with an independent decimal oracle. Ignored test to turn on: shortest_scale_law_as_stated in tests/sverif.rs, after its statement and assertions agree. Keep the original counterexample as evidence that d + k was false. Do not change implementation behavior to satisfy a false statement.
Files it may change: docs/sverif/dod.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/go.md.
Limits: docs and tests only. Do not change implementation, fixtures, oracle modules or dependencies. Each new test takes less than 5 seconds.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D3.11 and D5.17 are read, then reachable errors have named call witnesses and Length is listed without an invented public witness.
2. Given the compiled wasm module, when its rm_ exports are counted with Node, then the count is 19 and matches D5.8.
3. Given the corrected D4.17 and tests/sverif.rs, when the enabled scale-law test runs, then its decimal oracle checks the stated domain and the old x=0.125 counterexample remains explained.
4. Given the head, when cargo test --offline --test sverif and tools/gate.sh run, then no test is ignored for F5 and the gate exits 0 with GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-3-CITATION-GAPS
TITLE: Rounding SVERIF recheck fix 3: close permitted citation gaps
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md, D6.3. Resolve the twelve missing spec locators through permitted sources or a complete independent derivation. Check each source licence before use and register it in PROVENANCE.md. Do not read a paid standard, its draft, or an unpermitted work. Do not invent a locator or a read status. Keep a gap visible if no permitted proof exists. Ignored tests to turn on: none. Preserve the six Number type sections that closed D6.4. Run the bibliography generator for its generated outputs.
Files it may change: PROVENANCE.md, spec/round_decimals.yaml, spec/round_significant.yaml, spec/round_to_multiple.yaml, spec/divide_rounded.yaml, spec/write_fixed.yaml, spec/write_scientific.yaml, docs/bibliography/, docs/methods/, docs/pages/, docs/missing-citations.txt, src/decimals.rs, src/figures.rs, src/multiple.rs, src/format.rs, README.md.
Limits: source register, method and generated documentation only. No implementation change. Read only sources permitted by the repository owner.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the six methods, when its spec and bibliography entry are read, then every claimed source has a real locator and read status, or the method has a complete independent derivation with no false source claim.
2. Given the bibliography register, when python3 -I tools/bibliography.py --write and then --check run, then the generated files agree and the six Number type sections remain present.
3. Given the head, when cargo test --offline --doc and tools/gate.sh run, then all six examples pass and the gate exits 0 with GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-4-FIXTURE-COVERAGE-CLAIMS
TITLE: Rounding SVERIF recheck fix 4: state and prove the real coverage matrix
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md, D7.4 and D7.5. The immutable fixture file has f32 rows only for round_decimals, Exact-only writer rows and Overflow error rows only for decimal and significant rounding. Correct the statements to distinguish fixture coverage from fresh-point and dedicated edge-test coverage. Require independent tests for every missing function/type/reading and every reachable error category. Keep each missing combination visible until its test passes. Ignored tests to turn on: none. Do not change fixture values, fixture readers or oracle modules.
Files it may change: docs/sverif/dod.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: docs and tests only. Do not change tests/fixtures/, tests/common/ or tools/oracle/. Generate all new expected values. Each new test takes less than 5 seconds.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D7.4 and D7.5 are read, then their fixture claims match a count of the existing columns and name the independent tests that cover the remaining combinations.
2. Given tests/sverif.rs and the generated rows, when fresh replay and error tests run, then all float function/type/reading combinations and all reachable public error categories have passing witnesses.
3. Given the fixture manifest, when python3 -I tools/check_fixtures.py runs, then it reports fixtures: OK and no fixture, common reader or oracle module has changed.
4. Given the head, when tools/gate.sh runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-5-RUN-LOCAL-PACKAGE-GATE
TITLE: Rounding SVERIF recheck fix 5: isolate the unpacked package workspace
SIZE: m
DEPENDS_ON: none
TEXT: Finding F7 of docs/sverif/report.md, D7.13. The exact run-local gate fails because its extracted crate inherits the repository workspace. Isolate only the extracted package from that workspace, then run its tests with the current restricted PATH. Keep temporary and cache folders under target/. Do not change the repository Cargo.toml or hide a package-test failure. Ignored tests to turn on: none. The full gate, rather than a run of its remaining steps, is the proof.
Files it may change: tools/gate.sh.
Limits: package test isolation only. No dependency, workspace member, implementation or fixture change. Keep the package test nonempty and offline.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given TMPDIR and XDG_CACHE_HOME under target/, when tools/gate.sh unpacks the crate and runs its tests, then Cargo accepts the isolated package and at least one package test passes.
2. Given the package-test PATH, when the extracted tests run, then python3, node and git remain unavailable as before and an actual test failure still stops the gate.
3. Given the head, when mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh runs, then it exits 0 and its last line is GATE GREEN.
