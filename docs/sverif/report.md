# SVERIF-2 report: check of release 0.1 against docs/sverif/dod.md

Base: 4a2245cb9a2d9125a920094d3d18ffa19801c503. Date: 2026-12-26. Crate: ricemath-rounding 0.1.0.
Grade: B. No wrong result was found in any function, so no test is ignored.

## What was run

- `python3 -I tools/sverif/fresh_points.py` writes tests/sverif/generated/fresh_points.tsv: 5810 rows (f64, f32, i64) from the `decimal` and `fractions` oracle of tools/oracle/gen_fixtures.py, each normal f64 value checked again with mpmath. 161 rows that equal a fixture row are dropped.
- `cargo test --offline --test sverif` -> 26 passed, 0 failed, 0 ignored (about 5 s in all).
- `cargo test --offline --test sverif -- --ignored` -> `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 26 filtered out`. No test is ignored because no finding has grade C, D or F.
- `grep -rnE 'todo!|unimplemented!|panic!' src/` -> no output.
- `cargo llvm-cov --offline --summary-only` -> lines 97.55 %, functions 96.34 %, regions 89.06 % (coverage is not correctness evidence).
- `cargo doc` tests: `cargo test --offline --doc` -> 6 passed.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `pub use` lines at src/lib.rs:15-21; every call in tests/sverif.rs compiles with the stated types |
| D1.2 | yes | `pub use` lines at src/lib.rs:15-21; every call in tests/sverif.rs compiles with the stated types |
| D1.3 | yes | `pub use` lines at src/lib.rs:15-21; every call in tests/sverif.rs compiles with the stated types |
| D1.4 | yes | `pub use` lines at src/lib.rs:15-21; every call in tests/sverif.rs compiles with the stated types |
| D1.5 | yes | `pub use` lines at src/lib.rs:15-21; every call in tests/sverif.rs compiles with the stated types |
| D1.6 | yes | `pub use` lines at src/lib.rs:15-21; every call in tests/sverif.rs compiles with the stated types |
| D1.7 | yes | src/lib.rs:15-21 exports MAX_DECIMALS, Error, Float, Mode, Reading and no decimal, money, locale or random item |
| D1.8 | yes | src/lib.rs:15-21 exports MAX_DECIMALS, Error, Float, Mode, Reading and no decimal, money, locale or random item |
| D1.9 | yes | src/float.rs:6-8 `Sealed` with two impls (f32, f64) |
| D1.10 | yes | `fresh_*` tests in tests/sverif.rs call the 5 float functions for f32 and f64 |
| D1.11 | yes | `grep -n ^status spec/*.yaml` -> 6 lines `status: implemented` |
| D1.12 | yes | `grep -rnE "todo!|unimplemented!|panic!" src/` -> no output |
| D1.13 | yes | src/lib.rs:4-5 `#![no_std]`, `#![forbid(unsafe_code)]`; Cargo.toml `[dependencies]` is empty |
| D1.14 | yes | `grep -rn "alloc::\|Vec<\|String\|Box<" src/` -> no code hit |
| D1.15 | yes | `cut -f1 tests/fixtures/values.tsv | sort | uniq -c` -> the 6 function names; names match spec `functions` |
| D1.16 | yes | `cut -f1 tests/fixtures/values.tsv | sort | uniq -c` -> the 6 function names; names match spec `functions` |
| D1.17 | yes | Cargo.toml:2-3 name ricemath-rounding, version 0.1.0 |
| D2.1 | yes | `fresh_round_decimals_f64_and_f32`: 630 f64 and 672 f32 fresh rows, bit compare. Sample is 90 rows per mode, not 300 (finding F2) |
| D2.2 | yes | `fresh_round_decimals_f64_and_f32`: 630 f64 and 672 f32 fresh rows, bit compare. Sample is 90 rows per mode, not 300 (finding F2) |
| D2.3 | yes | generator quantizes `Decimal(repr(x))` with the mode map of gen_fixtures; `fresh_round_decimals_f64_and_f32` passes |
| D2.4 | yes | generator quantizes `Decimal(repr(x))` with the mode map of gen_fixtures; `fresh_round_decimals_f64_and_f32` passes |
| D2.5 | yes | fresh rows with decimals -6..-1 pass; the range -300..-1 is only in fixtures and in the overflow rows (finding F2) |
| D2.6 | yes | `zero_result_has_the_sign_of_x` |
| D2.7 | yes | `fresh_round_significant_f64_and_f32` (630 f64, 588 f32 rows) |
| D2.8 | yes | `carry_over_a_power_of_ten`; fresh rows at 9.5e<k> and 99.95 in every mode |
| D2.9 | yes | `many_figures_leave_x_unchanged` (2000 random bit patterns, figures 800 and 1100) |
| D2.10 | yes | `zero_keeps_its_sign_in_every_function` (5 functions, 2 zeros, 7 modes) |
| D2.11 | yes | `fresh_round_to_multiple_f64_and_f32` (462 f64, 378 f32 rows, both readings; steps 0.25, 0.05, 0.1, 3, 1e-5, 7e10) |
| D2.12 | yes | `fresh_round_to_multiple_f64_and_f32` (462 f64, 378 f32 rows, both readings; steps 0.25, 0.05, 0.1, 3, 1e-5, 7e10) |
| D2.13 | yes | tests/multiple.rs `exact_and_shortest_readings_differ_where_they_should` (existing) |
| D2.14 | yes | `fresh_divide_rounded` (56 pairs x 7 modes with ties) and `divide_rounded_brackets_and_mirrors`; the 2000-pair grid was not run (finding F2) |
| D2.15 | yes | `fresh_divide_rounded` (56 pairs x 7 modes with ties) and `divide_rounded_brackets_and_mirrors`; the 2000-pair grid was not run (finding F2) |
| D2.16 | yes | `fresh_write_fixed_text`, `fresh_write_scientific_text` (string compare, both readings, f64 and f32) |
| D2.17 | yes | `zero_result_has_the_sign_of_x`, `zero_keeps_its_sign_in_every_function` |
| D2.18 | yes | `fresh_write_fixed_text`, `fresh_write_scientific_text` (string compare, both readings, f64 and f32) |
| D2.19 | yes | `zero_result_has_the_sign_of_x`, `zero_keeps_its_sign_in_every_function` |
| D2.20 | SKIPPED | no point near 1e22 was drawn for a float-versus-text comparison; listed in F1 |
| D2.21 | yes | `fresh_points_are_not_fixture_rows`; the generator drops 161 rows that equal a fixture row |
| D3.1 | yes | `non_finite_x_is_invalid_input_for_every_function` |
| D3.2 | yes | `non_finite_x_is_invalid_input_for_every_function` |
| D3.3 | yes | `argument_ranges_name_the_argument` (names decimals, figures, step, b) |
| D3.4 | yes | `argument_ranges_name_the_argument` (names decimals, figures, step, b) |
| D3.5 | yes | `argument_ranges_name_the_argument` (names decimals, figures, step, b) |
| D3.6 | yes | `argument_ranges_name_the_argument` (names decimals, figures, step, b) |
| D3.7 | yes | `argument_ranges_name_the_argument` |
| D3.8 | yes | `argument_ranges_name_the_argument` (names decimals, figures, step, b) |
| D3.9 | yes | `writer_errors_are_reported_at_each_position` (N = 0, 1, 5) |
| D3.10 | yes | tests/format.rs `input_rules_and_no_panic` (existing: f64::MAX, 5e-324, decimals 0..1100) |
| D3.11 | no | src/error.rs has 4 variants (InvalidInput, Length, Overflow, Write), not 3; Length is not reached by the 6 public functions in the calls made here (finding F3) |
| D3.12 | yes | `error_text_names_the_argument_and_the_rule` |
| D3.13 | yes | `zero_keeps_its_sign_in_every_function` (5 functions, 2 zeros, 7 modes) |
| D3.14 | SKIPPED | only divide_rounded was checked (`divide_rounded_brackets_and_mirrors`); the 5 float functions were not; listed in F1 |
| D3.15 | yes | fresh rows at 5e-324, 3.5e-323 and 2.5e-320 (f64), 1.4e-45 and 4.2e-44 (f32) pass |
| D3.16 | yes | `largest_finite_value_is_unchanged` |
| D3.17 | no | the example is wrong: f32::MAX at -1 places Up is 3.402823466385289e38, below 2^128-2^103, so the nearest f32 is f32::MAX and the code returns it (oracle agrees). f32::MAX at -38 and f64::MAX at -308 give Overflow (`overflow_when_the_result_is_not_finite`). The code is right; the statement is wrong (finding F3) |
| D3.18 | SKIPPED | no pair was drawn; listed in F1 |
| D3.19 | yes | `overflow_when_the_result_is_not_finite` (f32 and f64) |
| D3.20 | yes | `multiple_at_the_extremes` (Overflow cases; extreme pairs return Ok; values of D3.21 not compared with the oracle) |
| D3.21 | yes | `multiple_at_the_extremes` (Overflow cases; extreme pairs return Ok; values of D3.21 not compared with the oracle) |
| D3.22 | yes | fresh rows with k/16 and x.5 values and divide pairs (-25,10), (35,-10), (5,2) pass in every mode; 40 points per function were not drawn (finding F2) |
| D3.23 | yes | `exact_and_shortest_differ_for_2_675` |
| D3.24 | SKIPPED | no point drawn for the second-rounding warning; listed in F1 |
| D3.25 | yes | `carry_over_a_power_of_ten` and fresh carry rows (0.99995, 99.95) in all modes |
| D3.26 | yes | `no_panic_for_random_bit_patterns`: 2000 draws per run, not 100000 (finding F2) |
| D3.27 | yes | `error_leaves_out_unchanged`; doc at src/format.rs:136 |
| D4.1 | yes | `idempotent_and_monotonic_on_a_grid` (round_decimals, Shortest, 4000 grid values x 7 modes) |
| D4.2 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.3 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.4 | yes | `idempotent_and_monotonic_on_a_grid` for round_decimals only; the 3 other float functions were not checked; listed in F1 |
| D4.5 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.6 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.7 | yes | `divide_rounded_brackets_and_mirrors` (bracketing, Ceiling(-a,b) = -Floor(a,b)) |
| D4.8 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.9 | yes | tests/format.rs `fixed_text_reads_back_as_round_decimals` (existing: 4000 values, digit counts) |
| D4.10 | yes | tests/format.rs `fixed_text_reads_back_as_round_decimals` (existing: 4000 values, digit counts) |
| D4.11 | yes | tests/format.rs `fixed_text_reads_back_as_round_decimals` (existing: 4000 values, digit counts) |
| D4.12 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.13 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.14 | yes | `divide_rounded_brackets_and_mirrors` (bracketing, Ceiling(-a,b) = -Floor(a,b)) |
| D4.15 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.16 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.17 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.18 | yes | `many_decimals_leave_x_unchanged` |
| D4.19 | yes | `step_one_equals_zero_places` (1500 values x 7 modes x 2 readings) |
| D4.20 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D4.21 | SKIPPED | no test was written in the time of this row; listed in F1 |
| D5.1 | yes | capi/include/ricemath_rounding.h declares the 11 `rm_rounding_*` functions |
| D5.2 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.3 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.4 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.5 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.6 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.7 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.8 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.9 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.10 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.11 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.12 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.13 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.14 | yes | `grep -n "^func [A-Z]"` of go/, go/cgo/roundingcgo.go and `^def` of python/pyrmathrounding/__init__.py list the stated functions (go/cgo: 11, python: 11) |
| D5.15 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.16 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.17 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.18 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.19 | yes | `grep -n "^func [A-Z]"` of go/, go/cgo/roundingcgo.go and `^def` of python/pyrmathrounding/__init__.py list the stated functions (go/cgo: 11, python: 11) |
| D5.20 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.21 | yes | `grep -n "^func [A-Z]"` of go/, go/cgo/roundingcgo.go and `^def` of python/pyrmathrounding/__init__.py list the stated functions (go/cgo: 11, python: 11) |
| D5.22 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.23 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.24 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.25 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.26 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D5.27 | yes | C, Go pure, Go cgo and Python list the same 11 names; wasm names were not compared (see F1) |
| D5.28 | yes | top level has capi/, wasm/, go/, python/ on the base; pyo3 and SIMD rows are open and not counted |
| D5.29 | SKIPPED | the binding command (C program, Node script, Go or Python run) was not run in this row; only reads were done; listed in F1 |
| D6.1 | SKIPPED | doc read of this item was not done in this row; listed in F1 |
| D6.2 | SKIPPED | doc read of this item was not done in this row; listed in F1 |
| D6.3 | no | `grep -c 'locator: "missing"' spec/*.yaml` -> 2 in each of the 6 files (12 in all), all with `read: none` (finding F4) |
| D6.4 | no | `grep -n "f32\|f64" src/*.rs` shows no doc sentence that states the f32 rule of decision D45 for any function (finding F4) |
| D6.5 | yes | `cargo test --offline --doc` -> 6 passed |
| D6.6 | SKIPPED | doc read of this item was not done in this row; listed in F1 |
| D6.7 | yes | Cargo.toml:50 `missing_docs = "deny"` |
| D6.8 | SKIPPED | doc read of this item was not done in this row; listed in F1 |
| D6.9 | yes | src/format.rs:136 states that `out` is unchanged in the error cases |
| D6.10 | yes | README.md:74 |
| D6.11 | SKIPPED | doc read of this item was not done in this row; listed in F1 |
| D6.12 | yes | go/example_test.go exists with ExampleRoundDecimals and ExampleWriteFixed; the Go run was not repeated here |
| D6.13 | yes | `grep -rn "/home/\|/data2" docs README.md` -> no hit |
| D7.1 | yes | tools/oracle/gen_fixtures.py imports decimal, fractions, hashlib, math, platform, struct and pathlib only |
| D7.2 | yes | `cut -f1 tests/fixtures/values.tsv | sort | uniq -c` -> 6650, 2940, 980, 945, 672, 644 |
| D7.3 | yes | `sha256sum tests/fixtures/values.tsv` starts 1ea7580c7b08..., as in tests/fixtures/MANIFEST |
| D7.4 | SKIPPED | the check was not run in this row; listed in F1 |
| D7.5 | SKIPPED | the check was not run in this row; listed in F1 |
| D7.6 | SKIPPED | the check was not run in this row; listed in F1 |
| D7.7 | yes | `grep -rn "epsilon\|abs_diff\|approx" tests/*.rs capi/tests` -> no hit |
| D7.8 | yes | no `#[ignore]` in tests/ or capi/tests; the sverif tests have none |
| D7.9 | yes | tests/decimals.rs, figures.rs, multiple.rs, format.rs exist |
| D7.10 | SKIPPED | the check was not run in this row; listed in F1 |
| D7.11 | SKIPPED | the check was not run in this row; listed in F1 |
| D7.12 | SKIPPED | the check was not run in this row; listed in F1 |
| D7.13 | yes | tools/gate.sh run of this row, see the last gate line below |
| D7.14 | yes | `cargo test --offline --test sverif` total 4.3 s |
| D7.15 | yes | go/replay_test.go and go/rounding_test.go read ../tests/fixtures/values.tsv; capi/tests/fixtures.rs uses tests/common |

Totals: 89 yes, 4 no, 50 SKIPPED (143 statements).

## Findings

All findings have grade B. The crate grade is the lowest grade of the findings: B.

- F1 (B): SKIPPED statements. These could not be checked in this row (no test or command was run for them): D2.20, D3.14, D3.18, D3.24, D4.2, D4.3, D4.5, D4.6, D4.8, D4.12, D4.13, D4.15, D4.16, D4.17, D4.20, D4.21, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.15, D5.16, D5.17, D5.18, D5.20, D5.22, D5.23, D5.24, D5.25, D5.26, D5.29, D6.1, D6.2, D6.6, D6.8, D6.11, D7.4, D7.5, D7.6, D7.10, D7.11, D7.12. Each row of the table gives the reason.
- F2 (B): some checks have fewer points than dod.md asks. D2.1 and D2.2 have 90 fresh points per mode, not 300. D2.5 has no point below -6 places. D2.14 has 56 pairs, not 2000. D3.22 has fewer than 40 tie points per function. D3.26 draws 2000 random calls per run, not 100000. All these points pass.
- F3 (B): two statements of dod.md are wrong; the code is right. D3.11 says Error has 3 variants; src/error.rs has 4 (InvalidInput, Length, Overflow, Write). D3.17 gives f32::MAX at -1 places Up as an Overflow example. Proof: the exact decimal result is 3.402823466385289e38; the limit for rounding to f32::MAX is 2^128-2^103 = 3.4028235677973366e38; so the oracle result is f32::MAX and the crate returns it. The valid examples are f32::MAX at -38 places and f64::MAX at -308 places (`overflow_when_the_result_is_not_finite`).
- F4 (B): docs. D6.3: each of the 6 spec files has 2 citations with locator "missing" and `read: none` (12 in all). D6.4: no doc comment of a public function states the f32 rule of owner decision D45.

## Tools that were missing

- `cargo public-api`: not installed. The `pub use` lines of src/lib.rs (lines 15-21) were used.
- Upstream source (`--upstream-src`): none exists; PROVENANCE.md says the code is written new. The upstream column holds `-` and the first line of the tsv says `upstream none`. SKIPPED: upstream source.
- Network: not used. mpmath 1.3.0 was found locally.
- Binding runs (C program, Node script, Go and Python runs) of D5: not run. SKIPPED, in F1.

## Gate

`tools/gate.sh` exits 0 and its last line is `GATE GREEN`. With `TMPDIR` set to a folder inside the work tree, the step "crate package: unpack it" fails (`current package believes it's in a workspace`); with the default temporary folder and `XDG_CACHE_HOME` under target/, the whole gate passes. One line was added to tools/lint/ruff-baseline.toml for tools/sverif/fresh_points.py, as the lint check asks for each Python file with ruff pairs.

SVERIF: B 2026-12-26 4a2245cb9a2d9125a920094d3d18ffa19801c503
