SVERIF definitions of done, written from the inputs only, 2026-12-26, base 4a2245cb9a2d9125a920094d3d18ffa19801c503

## Input limits

Read: PLAN.md, all 6 files of spec/, PROVENANCE.md, the `pub use` lines of src/lib.rs, the header capi/include/ricemath_rounding.h, and the public names (by line filter) of wasm/src/lib.rs, wasm/js/index.d.ts, go/*.go, go/cgo/roundingcgo.go and python/pyrmathrounding/. Not read: bodies in src/, tests/, capi/tests/, go/*_test.go, python/*/tests/, tools/oracle/. No test was run for this file.

- SKIPPED: upstream source. PROVENANCE.md says the code is written new from the mathematics and no upstream code is ported. There is no pinned upstream crate for route X. The only upstream reference is the Python `decimal` module (names and rules of the modes; spec citations have `read: none`). Python `decimal` is used as route X for new points; route O is tools/oracle (exact `decimal` and `fractions` arithmetic on the exact float value).
- SKIPPED: no download was tried. The two ricemath-roots URLs in PROVENANCE.md are CI-template files and not rounding sources.
- The spec files carry no numeric tolerance. Where a statement says "tolerance", the spec rule is: bit-exact for floats (nearest float of the exact decimal result), exact text for write_*, exact integer for divide_rounded. SVERIF-2 must treat any wider tolerance as a finding (D7).
- PLAN.md has no "items not in 0.1 and later" list. Its only scope limit is: no decimal number type, no money type, no locale text, no random rounding. No upstream public function list exists, so D1.8 is a check of that limit and not of an upstream list.
- PLAN.md says "seven modes". The spec names Mode and Reading (Mode: HalfEven, HalfUp, HalfDown, Up, Down, Ceiling, Floor; Reading: Exact, Shortest).
- Mode and Reading have no spec file; their rules come from the spec formula texts and PLAN.md.

Check names: O = fresh oracle point (not in tests/fixtures/), X = Python `decimal`, P = property over generated input, R = read of a public signature or doc, C = a command.

## D1 Scope complete

| id | statement | input | how SVERIF-2 checks it |
|---|---|---|---|
| D1.1 | `round_decimals<T: Float>(x: T, decimals: i32, mode: Mode, reading: Reading) -> Result<T, Error>` exists and is exported from src/lib.rs. | spec/round_decimals.yaml signatures; PLAN.md Functions | R: `grep -n 'pub use' src/lib.rs` and the signature line |
| D1.2 | `round_significant<T: Float>(x, figures: u32, mode, reading) -> Result<T, Error>` exists and is exported. | spec/round_significant.yaml | R as D1.1 |
| D1.3 | `round_to_multiple<T: Float>(x, step, mode, reading) -> Result<T, Error>` exists and is exported. | spec/round_to_multiple.yaml | R as D1.1 |
| D1.4 | `divide_rounded(a: i64, b: i64, mode: Mode) -> Result<i64, Error>` exists and is exported, with no float in the signature. | spec/divide_rounded.yaml | R as D1.1 |
| D1.5 | `write_fixed<T: Float, W: Write>(x, decimals: u32, mode, reading, out: &mut W) -> Result<(), Error>` exists and is exported. | spec/write_fixed.yaml | R as D1.1 |
| D1.6 | `write_scientific<T: Float, W: Write>(x, decimals: u32, mode, reading, out: &mut W) -> Result<(), Error>` exists and is exported. | spec/write_scientific.yaml | R as D1.1 |
| D1.7 | Types `Mode` (7 variants: HalfEven, HalfUp, HalfDown, Up, Down, Ceiling, Floor), `Reading` (Exact, Shortest), `Error`, trait `Float` and constant `MAX_DECIMALS` (= 1100, i32) are public. | PLAN.md Functions (`mode`); spec/round_decimals.yaml range_note | R: `grep -n 'pub use\|pub const' src/` filtered to those names; count the variants |
| D1.8 | No decimal number type, money type, locale text or random rounding mode is exported. | PLAN.md "Limits of the scope" | R: public item list of src/lib.rs has no such name |
| D1.9 | The `Float` trait is sealed and implemented for f32 and f64 only. | PLAN.md Functions (sealed trait `Float`); spec `types` fields | R: `grep -n 'Sealed\|impl Float for' src/float.rs` shows exactly two impls |
| D1.10 | Every spec with `types: f64, f32` works for both: each of the 5 float functions compiles and runs for f32 and for f64 in a fresh call. | the 5 float specs, `types` | C: a short scratch program in target/sverif-tmp calling each function with both types |
| D1.11 | All 6 spec files have `status: implemented`; none has `status: planned`. | spec/*.yaml status | C: `grep -n '^status:' spec/*.yaml` prints 6 lines, all implemented |
| D1.12 | `src/` has no `todo!`, `unimplemented!`, `unreachable!` used as a stub, or stub error text. | PLAN.md Status | C: `grep -rn 'todo!\|unimplemented!' src/` prints nothing; read any `unreachable!` hit |
| D1.13 | The crate is `no_std`, has no `unsafe` and no dependency. | PLAN.md Design | C: `grep -n 'no_std\|forbid(unsafe' src/lib.rs`; `grep -n -A5 '^\[dependencies\]' Cargo.toml` is empty |
| D1.14 | The crate has no allocation: no `alloc`, `Vec`, `String` or `Box` in src/ outside tests. | PLAN.md Design, summary line | C: `grep -rn 'alloc::\|Vec<\|String\|Box<' src/` |
| D1.15 | The fixture file has the functions named by every spec `fixture.function`: round_decimals, round_significant, round_to_multiple, divide_rounded, format_fixed, format_scientific. | spec `fixture` fields | C: `cut -f1 tests/fixtures/values.tsv | sort | uniq -c` |
| D1.16 | Every public function name of the five modules in PLAN.md section Functions appears in a spec file; no spec names a function that does not exist. | PLAN.md Functions; spec `functions` | C: compare `grep -h -A2 '^functions' spec/*.yaml` with `pub fn` of src/ |
| D1.17 | Package name is `ricemath-rounding`, version 0.1.0. | PLAN.md header; task text | C: `grep -n '^name\|^version' Cargo.toml` |

## D2 Formula correct

Tolerance: bit-exact for floats, exact text for write_*, exact integer for divide_rounded (spec formula and validation text).

| id | statement | input | how SVERIF-2 checks it |
|---|---|---|---|
| D2.1 | `round_decimals` returns the float nearest to the exact decimal result of rounding the exact binary value of x at `decimals` places, for Reading::Exact and each of the 7 modes, f64. | spec/round_decimals.yaml formula | O: at least 300 fresh points per mode (not in values.tsv), bit compare |
| D2.2 | The same for f32 inputs, compared as f32 bits. | spec/round_decimals.yaml types | O: at least 300 fresh f32 points |
| D2.3 | With Reading::Shortest the digits used are the shortest round-trip decimal text of x, and the mode applies to that text. | spec/round_decimals.yaml formula | X: Python `repr(x)` into `decimal.Decimal`, quantize with the matching Python rounding constant; at least 200 points |
| D2.4 | Mode mapping to Python `decimal`: HalfEven=ROUND_HALF_EVEN, HalfUp=ROUND_HALF_UP, HalfDown=ROUND_HALF_DOWN, Up=ROUND_UP (away from zero), Down=ROUND_DOWN (toward zero), Ceiling=ROUND_CEILING, Floor=ROUND_FLOOR. | spec/divide_rounded.yaml formula; PROVENANCE.md Methods | X: all 7 modes on the points {±0.5, ±1.5, ±2.5, ±0.25, ±0.75} at 0 and 1 places |
| D2.5 | A negative `decimals` rounds to tens, hundreds and so on: round_decimals(1250.0, -2, HalfEven, Exact) = 1200.0, and (1350.0, -2) = 1400.0. | spec/round_decimals.yaml summary | O: fresh points with decimals from -300 to -1 |
| D2.6 | `round_decimals` result zero has the sign of x, including for negative x that rounds to zero. | spec/round_decimals.yaml formula | O: -0.0004 at 2 places gives bit pattern of -0.0 for all modes except Floor and Up; read the actual expected value from the oracle |
| D2.7 | `round_significant` rounds to `figures` significant digits; leading zeros do not count. | spec/round_significant.yaml formula | O: at least 300 fresh points per mode, f64 and f32 |
| D2.8 | A carry in round_significant can add an integer digit (for example 9.96 to 2 figures gives 10). | spec/round_significant.yaml formula | O: points 9.96, 99.5, 0.0996, 9.5e300 in every mode |
| D2.9 | `figures` larger than the digits of x leaves x unchanged (bit equal). | spec/round_significant.yaml formula | P: x from random bit patterns, figures = 800 and 1100, Exact reading |
| D2.10 | Zero keeps its sign in round_significant. | spec/round_significant.yaml formula | O: +0.0 and -0.0 with figures 1 and 5 |
| D2.11 | `round_to_multiple` returns the float nearest to the exact multiple chosen by the mode on the exact ratio x / step (never a float division). | spec/round_to_multiple.yaml formula | O: at least 300 fresh points per mode with steps 0.25, 0.05, 0.1, 3, 1e-5, 7e10 |
| D2.12 | round_to_multiple with Reading::Shortest uses the shortest decimal texts of x and step. | spec/round_to_multiple.yaml formula | X: Decimal(repr(x)) / Decimal(repr(step)) with the matching rounding; 200 points |
| D2.13 | The two readings differ where expected: round_to_multiple(0.3, 0.1, HalfEven, Exact) and Shortest give the results of the oracle, and they are not equal for at least one pair in the sample. | spec/round_to_multiple.yaml validation (difference of the two readings) | O: find at least one pair; report the pair |
| D2.14 | `divide_rounded(a, b, mode)` equals the exact quotient rounded by the mode, for all 7 modes, signs of a and b, and ties. | spec/divide_rounded.yaml formula | X: Python `fractions.Fraction(a, b)` with a hand-free reference (decimal with 40 digits precision); 2000 fresh pairs plus a full grid a in -40..40, b in -9..9 (b != 0) |
| D2.15 | `divide_rounded` tie rule: a tie is a remainder of exactly half of b (b even). Up goes away from zero, Down toward zero, Ceiling toward +inf, Floor toward -inf. | spec/divide_rounded.yaml formula | C: the grid of D2.14, split by tie |
| D2.16 | `write_fixed` gives the exact text of one rounding of the digits of x at `decimals` places, with trailing zeros and no point for 0 places. | spec/write_fixed.yaml formula | O: at least 300 fresh points per mode; compare strings |
| D2.17 | `write_fixed` keeps the sign for a zero result (-0.00). | spec/write_fixed.yaml formula | O: -0.001 with 2 places in HalfEven gives "-0.00" |
| D2.18 | `write_scientific` gives the exact text with `decimals` places after the first digit, no plus sign and no leading zeros in the exponent (1.5 with 2 places is 1.50e0). | spec/write_scientific.yaml formula | O: at least 300 fresh points per mode; string compare; regex `^-?\d(\.\d+)?e-?\d+$` |
| D2.19 | `write_scientific` writes zero as 0e0, 0.00e0 and so on, with the sign kept. | spec/write_scientific.yaml formula | O: ±0.0 with decimals 0, 2, 7 |
| D2.20 | A write_* text is a single rounding: it is not equal to rounding to a float first. For a point where round_decimals (a float) and write_fixed differ in the printed digits, write_fixed matches the oracle. | PLAN.md Functions (never a second rounding) | O: at least 20 points near 1e22, 0.1+k·0.1 and ties |
| D2.21 | The formula check of D2.1 to D2.20 uses oracle points that are not in tests/fixtures/values.tsv. | task text D2 | C: `grep -c` each fresh point's args in values.tsv returns 0 |

## D3 Edges

| id | statement | input | how SVERIF-2 checks it |
|---|---|---|---|
| D3.1 | Each of the 3 round_* float functions returns `InvalidInput` for NaN, +inf, -inf in x, in f64 and f32. | spec range_note of round_decimals, round_significant, round_to_multiple | C: 3 functions × 3 values × 2 types = 18 calls |
| D3.2 | Each of the 2 write_* functions returns `InvalidInput` for NaN and ±inf. | spec/write_fixed.yaml range_note | C: 12 calls |
| D3.3 | `round_decimals` accepts decimals = ±1100 and returns `InvalidInput` for ±1101, i32::MIN and i32::MAX. | spec/round_decimals.yaml range_note | C: 6 calls; check the error names `decimals` |
| D3.4 | `round_significant` returns `InvalidInput` naming `figures` for figures = 0 and accepts 1 and u32::MAX without panic. | spec/round_significant.yaml range_note | C: 3 calls |
| D3.5 | `round_to_multiple` returns `InvalidInput` naming `step` for step = 0, step < 0, NaN, ±inf, and naming `x` for non-finite x. | spec/round_to_multiple.yaml range_note | C: 8 calls; compare the name field |
| D3.6 | `divide_rounded(a, 0, mode)` returns `InvalidInput` naming `b`, for all 7 modes. | spec/divide_rounded.yaml range_note | C: 7 calls |
| D3.7 | `divide_rounded(i64::MIN, -1, mode)` returns `Overflow` for all 7 modes; `divide_rounded(i64::MIN, 1, mode)` and `(i64::MAX, -1, mode)` do not. | spec/divide_rounded.yaml range_note | C: 7 + 14 calls |
| D3.8 | `write_fixed` and `write_scientific` return `InvalidInput` for decimals > 1100 and accept 1100. | spec/write_fixed.yaml range_note | C: 4 calls |
| D3.9 | `write_*` returns `Error::Write` when the writer reports an error, at the first write and at a later write. | spec/write_fixed.yaml range_note | C: a failing writer that fails after N bytes for N = 0, 1, 5 |
| D3.10 | `write_*` returns `Overflow` when the digits do not fit the internal buffer; for the largest f64 with decimals = 1100 the result is Ok or Overflow and never a panic. | spec/write_fixed.yaml range_note | C: f64::MAX, f32::MAX, smallest subnormal with decimals 0, 1, 1100 |
| D3.11 | The 4 variants of `Error` are InvalidInput, Length, Overflow and Write. Public-call witnesses are required only for the reachable ones: InvalidInput (non-finite x, D3.1), Overflow (result not finite, D3.7), Write (writer failure, D3.9). Length has no public witness: no current rounding call creates it. | src/error.rs variant names | C: D3.1, D3.7, D3.9 give one of each reachable variant; list the call used for each |
| D3.12 | Error text: InvalidInput prints "name: reason"; Overflow prints the function name; Write prints a fixed text. | PLAN.md Design (an error names the argument and the rule) | C: `format!("{e}")` for each variant |
| D3.13 | For 0.0 and -0.0 as x, every float function returns Ok, with the sign of x kept (round_*) or written (write_*). | spec formulas (sign of zero) | C: 5 functions × 2 zeros × 7 modes |
| D3.14 | Negative numbers: for each mode, the result for -x equals the sign-mirrored result for x with Up/Down/HalfUp/HalfDown/HalfEven, and Ceiling(-x) = -Floor(x). | spec/divide_rounded.yaml formula | P: 1000 random x for each of the 5 float functions |
| D3.15 | Subnormal x (smallest positive, largest subnormal, f32 and f64) gives Ok in all round_* functions and the oracle value. | PLAN.md Design (no panic for any input) | O: 6 points per function per type |
| D3.16 | The largest finite value (f64::MAX, f32::MAX) with decimals ≥ 0 returns x unchanged in round_decimals and no panic in all functions. | spec/round_decimals.yaml formula | C: 2 values × 5 functions |
| D3.17 | `round_decimals` returns `Overflow` when the rounded result is not finite in the float type: for example f32::MAX at -38 places in Up mode, f64::MAX at -308 places in Up mode. | spec/round_decimals.yaml range_note | O: oracle says not finite; the crate returns Overflow |
| D3.18 | f32 overflow where f64 is fine: a value that is a finite f64 above f32::MAX is not an input for the f32 function. A decimal result between f32::MAX and the next decimal step gives Overflow for f32 and Ok for f64 of the same decimal. | PLAN.md Design (Integer results that do not fit give Overflow) | O: 3 points near 3.4028235e38 |
| D3.19 | `round_significant` returns `Overflow` when the result is not finite (for example f32::MAX at 1 figure in Up mode). | spec/round_significant.yaml range_note | O: 4 points |
| D3.20 | `round_to_multiple` returns `Overflow` when the result is too large for the float type (x = f64::MAX, step = 1e308 and mode Up; f32 equivalent). | spec/round_to_multiple.yaml range_note | C: 4 calls; the oracle result is not finite |
| D3.21 | `round_to_multiple` works at the extremes of the 6144-bit buffer: x = f64::MAX with step = smallest subnormal, and x = smallest subnormal with step = f64::MAX, without panic. | spec/round_to_multiple.yaml range_note (6144 bits fits every finite f32 and f64) | C: 4 calls, compared with the oracle |
| D3.22 | Each tie point is hit in every mode: values with a remainder of exactly half a unit at decimals 0, 1, 2, -1, for round_decimals, round_significant, round_to_multiple and divide_rounded. | spec formulas (a tie) | O: 40 tie points per function |
| D3.23 | Shortest vs Exact regime change: 2.675 at 2 places in HalfEven gives 2.67 (Exact) and 2.68 (Shortest) for f64. | spec/round_decimals.yaml formula | X: Python `Decimal(2.675)` and `Decimal(repr(2.675))` |
| D3.24 | Exact reading with a directed mode in round_significant can change on a second rounding (spec warning): check at least 5 points where the nearest float of the decimal lies above or below it, against the oracle. | spec/round_significant.yaml formula | O: 5 points |
| D3.25 | The carry across a power of 10: 9.995 at 2 places, 99.99 at 1 place, 0.9995 at 3 places in every mode. | spec/round_decimals.yaml formula | O: 3 points × 7 modes |
| D3.26 | No function panics for any input: 100,000 random f64 bit patterns and 100,000 random f32 bit patterns with random parameters in range and out of range return Ok or Err. | PLAN.md Design | P: run in a scratch program in target/sverif-tmp with `catch_unwind` not needed (a panic stops it) |
| D3.27 | A function that returns an error leaves `out` unchanged where that costs nothing, and its doc comment says so. | PLAN.md Design | C: call write_fixed with NaN and an out holding "abc"; read the doc comment |

## D4 Properties

| id | statement | input | how SVERIF-2 checks it |
|---|---|---|---|
| D4.1 | Idempotence: round_decimals(round_decimals(x, d, m, Shortest), d, m, Shortest) equals the first result, for all modes, d ≥ 0. | spec/round_significant.yaml validation (idempotent); field | P: 5000 random values per mode |
| D4.2 | Idempotence for round_significant (Shortest) and for integers in Exact reading, f32 and f64. | spec/round_significant.yaml validation | P: 5000 values |
| D4.3 | Idempotence for round_to_multiple on its own output where the multiple is exactly representable (step = 0.25, 0.5, 2, 1024). | spec/round_to_multiple.yaml formula | P: 5000 values |
| D4.4 | Monotonicity: x ≤ y implies round(x) ≤ round(y) for each of the 7 modes and the 4 float rounding functions. | field | P: 5000 sorted pairs per function and mode |
| D4.5 | Each result is within one unit of x: |round_decimals(x, d) − x| ≤ 10^−d (tolerance: one float step of the result); |round_to_multiple(x, s) − x| ≤ s. | spec/round_to_multiple.yaml validation (within one step) | P: 5000 values per function |
| D4.6 | Half modes error at most half a unit: for HalfEven, HalfUp, HalfDown, |round(x) − x| ≤ 0.5 unit (plus one float step). | field | P: 5000 values |
| D4.7 | Bracketing: Floor(x) ≤ x ≤ Ceiling(x) and Down(x), Up(x) lie on the correct side by the sign of x; Floor ≤ any half mode ≤ Ceiling. | spec/divide_rounded.yaml formula | P: 5000 values |
| D4.8 | Floor and Ceiling differ by at most one unit and agree when x is already on the grid. | field | P: 5000 values |
| D4.9 | Round trip: write_fixed text parsed with the Python `decimal` module equals the oracle round of x at that place; and parsing the text as f64 gives round_decimals(x, d, m, Exact) bit for bit when the decimal is representable in the type. | spec/write_fixed.yaml validation (reads back as round_decimals) | P: 2000 values |
| D4.10 | write_fixed output has exactly `decimals` digits after the point, and no point when decimals = 0. | spec/write_fixed.yaml formula | P: regex over 4000 values |
| D4.11 | write_scientific output has exactly `decimals` digits after the first digit; the mantissa is in [1, 10) except for zero. | spec/write_scientific.yaml validation | P: 4000 values |
| D4.12 | write_fixed and write_scientific describe the same decimal: for a value and digit counts that agree, the digit strings are equal. | PLAN.md Functions (the exact decimal text) | P: 2000 values, compare the digits after the right shift |
| D4.13 | divide_rounded identity: for b ≠ 0 and the Down mode, a = b·q + r with |r| < |b| and r of the sign of a; Floor and Ceiling differ by 1 exactly when r ≠ 0. | spec/divide_rounded.yaml formula | P: 5000 pairs |
| D4.14 | divide_rounded symmetry: (−a, b) and (a, −b) give the negative of (a, b) for the 5 symmetric modes; Ceiling(−a, b) = −Floor(a, b). | field | P: 5000 pairs |
| D4.15 | divide_rounded with b = 1 returns a; with b = a returns 1 (a ≠ 0). | field | C: 7 modes × 20 values |
| D4.16 | Conservation: for round_to_multiple with step s and mode Down, x − result has the sign of x and absolute value < s. | field | P: 2000 values |
| D4.17 | Scale law: round_decimals(x·10^k, d − k) equals round_decimals(x, d)·10^k in decimal text for Shortest reading. It holds when x has a finite decimal text, x·10^k is exact (so its shortest text is the shifted text of x), and d − k is in range. The form with d + k is false: x=0.125, d=0, k=1 gives 1.2 versus 0. | field | P: x=n/8 for n=1..1000, d=0..3, k=0..2, compared with an exact integer decimal oracle (`shortest_scale_law_as_stated`); `scale_law_with_d_plus_k_is_false` keeps the counterexample |
| D4.18 | Limit: as decimals grows past the digits of x (≥ 400 for f64, ≥ 160 for f32 with Exact), round_decimals returns x bit for bit. | spec/round_decimals.yaml formula | P: 2000 values |
| D4.19 | round_to_multiple with step = 1 equals round_decimals with 0 places for the same mode and reading. | spec formulas | P: 5000 values × 7 modes |
| D4.20 | round_to_multiple with step = 10^−d (written as the f64 nearest) and Shortest reading equals round_decimals with d places, for d from 1 to 6. | spec formulas | P: 2000 values |
| D4.21 | The two modes HalfEven and HalfUp differ only on exact ties; HalfDown and HalfUp differ only on exact ties. | spec/divide_rounded.yaml formula | P: 5000 pairs; count the differences off ties = 0 |

## D5 Bindings agree

Surfaces present on the base: C (capi/), wasm (wasm/ with JS in wasm/js/), Go pure (go/), Go cgo (go/cgo/), Python ctypes (python/pyrmathrounding/). A function an open binding row will add is not a finding.

| id | statement | input | how SVERIF-2 checks it |
|---|---|---|---|
| D5.1 | C header exports 11 functions: rm_rounding_round_decimals, round_decimals_f32, round_significant, round_significant_f32, round_to_multiple, round_to_multiple_f32, write_fixed, write_fixed_f32, write_scientific, write_scientific_f32, divide_rounded. | capi/include/ricemath_rounding.h | R: `grep -c 'int32_t rm_rounding_' capi/include/ricemath_rounding.h` is 11 |
| D5.2 | Each C function returns int32_t status and takes a `rm_rounding_detail *` (kind, argument[32], reason[80]); the header and the Rust source of capi/src agree on the symbols. | capi/include/ricemath_rounding.h | C: `grep -n 'no_mangle' capi/src/lib.rs`; compare names with the header |
| D5.3 | C maps all 3 error variants (InvalidInput, Overflow, Write) and the buffer-size case (`needed` of the write_* functions) to distinct `kind` values. | header: needed, capacity, kind | C: compile a scratch C program in target/sverif-tmp; call D3 cases and read `kind` |
| D5.4 | C write_* with a too small `capacity` sets `needed` and does not write past `capacity`. | header: capacity, needed | C: capacity 0, 1, needed−1, needed |
| D5.5 | C replays the fresh points of D2 with the same bits as Rust for f64 and f32. | PLAN.md Rows item 4 | O: 100 fresh points per function |
| D5.6 | C rejects an unknown mode (7, −1) and an unknown reading (2, −1) with the invalid input status. | header: int32_t mode, reading | C: 4 calls |
| D5.7 | C passes the same D3 error cases as Rust (D3.1 to D3.8) with the same names in `argument`. | spec range_notes | C: 40 calls |
| D5.8 | wasm exports 19 names: the 11 function-name forms rm_round_decimals, rm_round_decimals_f32, rm_round_significant, rm_round_significant_f32, rm_round_to_multiple, rm_round_to_multiple_f32, rm_divide_rounded, rm_write_fixed, rm_write_fixed_f32, rm_write_scientific, rm_write_scientific_f32, plus the error and text accessors (rm_error_kind, rm_error_argument_ptr/len, rm_error_reason_ptr/len, rm_text_ptr/len, rm_release), which is 19 rm_ exports in the compiled module. | wasm/src/lib.rs `pub extern "C"` names | R: `grep -n 'pub extern' wasm/src/lib.rs` |
| D5.9 | The JS package exposes roundDecimals(+F32), roundSignificant(+F32), roundToMultiple(+F32), divideRounded, writeFixed(+F32), writeScientific(+F32), init, RoundingError and types Mode and Reading. | wasm/js/index.d.ts | R: `grep -n '^export' wasm/js/index.d.ts` |
| D5.10 | The JS Mode names are halfEven, halfUp, halfDown, up, down, ceiling, floor and match the Rust variants one to one. | wasm/js/index.d.ts line 2 | R: compare lists |
| D5.11 | The JS ErrorKind has the values input, length, overflow, internal; every Rust Error variant maps to one: InvalidInput to input, Overflow to overflow, Write to a value that the file states (SVERIF-2 reports it). | wasm/js/index.d.ts line 6 | C: Node script in target/sverif-tmp calling D3 cases and printing the kind |
| D5.12 | The JS divideRounded takes bigint and number and returns bigint; i64::MIN / −1 gives an overflow kind and the full i64 range survives. | wasm/js/index.d.ts | C: Node script: 2^63−1, −2^63 |
| D5.13 | wasm replays the fresh points of D2 with the same bits (f64 as number, f32 as Math.fround) and the same text. | PLAN.md Rows item 4 | O: 100 fresh points per function in Node |
| D5.14 | Go pure exposes RoundDecimals, RoundSignificant, RoundToMultiple (generic over Float), WriteFixed, WriteScientific (generic with io.Writer) and DivideRounded(int64, int64, Mode). | go/*.go `^func [A-Z]` | R: `grep -n '^func [A-Z]' go/*.go` (non-test) |
| D5.15 | Go pure Mode has 7 values and Reading has 2, with String methods; they match the Rust variants in order. | go/mode.go | R: constants list |
| D5.16 | Go pure errors: InvalidInputError (argument and reason), LengthError, OverflowError, WriteError; the sentinels ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite work with errors.Is. | go/errors.go | C: `go run` of a scratch program in target/sverif-tmp with the D3 cases |
| D5.17 | Go pure maps every Rust Error variant: InvalidInput to ErrInvalidInput, Overflow to ErrOverflow, Write to ErrWrite, Length to ErrLength. Rust and Go both define Length; no current rounding call creates it. | go/errors.go | R + C |
| D5.18 | Go pure replays the fresh D2 points with the same bits for float64 and float32 and the same text. | PLAN.md Rows | O: 100 fresh points per function |
| D5.19 | Go cgo exposes 11 functions: RoundDecimals(+F32), RoundSignificant(+F32), RoundToMultiple(+F32), WriteFixed(+F32), WriteScientific(+F32), DivideRounded, using the Mode and Reading of the pure package. | go/cgo/roundingcgo.go | R: `grep -n '^func [A-Z]' go/cgo/roundingcgo.go` prints 11 |
| D5.20 | Go cgo and Go pure return equal results (value, text and error category) on 2000 random calls. | owner decisions plans 13 and 41 | P: scratch program that imports both packages |
| D5.21 | Python exposes 11 functions: round_decimals(+_f32), round_significant(+_f32), round_to_multiple(+_f32), write_fixed(+_f32), write_scientific(+_f32), divide_rounded, and the classes RoundingError and RoundingOverflowError (a subclass of OverflowError and of ValueError). | python/pyrmathrounding/__init__.py `__all__` | R: `sed -n 19,33p python/pyrmathrounding/__init__.py` |
| D5.22 | Python Mode strings are half_even, half_up, half_down, up, down, ceiling, floor with codes 0 to 6; Reading strings exact and shortest with codes 0 and 1; defaults half_even and exact. | python/pyrmathrounding/__init__.py lines 38 to 45 | R |
| D5.23 | Python maps InvalidInput to RoundingError (a ValueError) and Overflow to RoundingOverflowError; Write cannot occur (the writer is a buffer) or maps to RoundingError. | python/pyrmathrounding/_errors.py | C: D3 cases through ctypes in target/sverif-tmp |
| D5.24 | Python rejects out-of-range ints (decimals beyond i32 or u32, a beyond i64) and bad types with RoundingError before the C call. | python/pyrmathrounding/__init__.py `_int`, `_float` | C: 6 calls |
| D5.25 | Python replays the fresh D2 points with the same float bits (struct pack compare) and the same text. | PLAN.md Rows | O: 100 fresh points per function |
| D5.26 | Python round_*_f32 functions return a float that is exactly an f32 value. | python/pyrmathrounding/__init__.py names | P: `struct.unpack('f', struct.pack('f', r)) == r` for 1000 values |
| D5.27 | The 11 functions are the same set in C, Go pure, Go cgo, Python and wasm (wasm has the 11 forms of D5.8). The Rust set has 6 generic functions that map to 11. | PLAN.md Functions; the surfaces | R: tabulate names by surface; report any missing |
| D5.28 | A binding surface named in PLAN.md Rows (C, wasm, Python) but not present on the base, and pyo3, SIMD and others open in the task service, are not findings. | task text D5 | R: `ls` of the top level |
| D5.29 | The PLAN.md sentence that calls C, wasm, Python "later" while they are in the done bar is at most a doc finding. | task text D5 | R: PLAN.md Rows item 4 |

## D6 Docs

| id | statement | input | how SVERIF-2 checks it |
|---|---|---|---|
| D6.1 | Each of the 6 public functions has a doc comment that states the units (decimal places, significant figures, step), the valid range and the error for out-of-range input. | spec range_note fields | R: `cargo doc` text or `grep -n -B25 'pub fn ' src/*.rs` filtered to lines starting `///` |
| D6.2 | Each of the 6 public functions has a citation in its doc comment or the spec that matches the spec citation (Wikipedia and Python decimal). | spec `citations` | R |
| D6.3 | Each spec citation has a `locator`; "missing" locators and `read: none` are listed as doc findings. | spec `citations` | C: `grep -c 'locator: "missing"' spec/*.yaml` |
| D6.4 | Each function doc states the f32 rule: the functions use the caller's number type (no published f64 coefficients), and none computes in f64 and rounds twice. | owner decision D45 | R: the sentence for each of 6 functions; check that f32 results are not an f64 result rounded again (compare with the oracle in D2.2) |
| D6.5 | Each of the 6 public functions has one doc example that compiles and runs. | task text D6 | C: `cargo test --doc` lists at least 6 doc tests ok |
| D6.6 | Types Mode, Reading, Error, trait Float and the constant MAX_DECIMALS have doc comments; each Mode variant states its rule (tie and direction). | src/mode.rs | R: `grep -n -B3 '^\s*[A-Z][A-Za-z]*,' src/mode.rs` |
| D6.7 | `#![deny(missing_docs)]` or an equal lint is set for the crate. | gate | R: `grep -n 'missing_docs' src/lib.rs` |
| D6.8 | The docs of round_to_multiple state the 6144-bit buffer limit; write_* state MAX_DECIMALS 1100 and the Overflow case. | spec range_notes | R |
| D6.9 | The docs state that a function that returns an error leaves `out` unchanged where that costs nothing. | PLAN.md Design | R: doc comments of write_fixed, write_scientific |
| D6.10 | README or crate docs state the scope limit: no decimal type, no money type, no locale text, no random rounding. | PLAN.md Limits of the scope | R: `grep -n -i 'money\|locale' README.md src/lib.rs` |
| D6.11 | Each binding README or doc (docs/c-api.md, docs/go.md, wasm/js/README, python/README.md) lists the same functions as D5.27. | docs/ files | R: compare names |
| D6.12 | The Go docs have examples that run (go/example_test.go exists) and the gate runs them. | go/ file list | C: `ls go/example_test.go`; `go test -run Example ./...` |
| D6.13 | Documents name no machine, no development branch and no absolute path of the machine. | task text Limits | C: a grep of docs/ and README.md for a home-folder path prefix is empty |

## D7 Tests mean what they say

| id | statement | input | how SVERIF-2 checks it |
|---|---|---|---|
| D7.1 | tests/fixtures/values.tsv comes from the generator in tools/oracle and not from the crate: the generator imports no crate code and uses `decimal` and `fractions`. | PLAN.md Fixtures; project rule on fixtures | R: `grep -n 'import\|subprocess' tools/oracle/gen_fixtures.py` (names only) |
| D7.2 | The fixture file has the columns function, args, error, value, scale; rows per function match the spec counts: round_decimals 6650, round_significant 2940, round_to_multiple 980, divide_rounded 945, format_fixed 672, format_scientific 644. | spec validation texts | C: `cut -f1 tests/fixtures/values.tsv | sort | uniq -c` |
| D7.3 | tests/fixtures/MANIFEST lists values.tsv with a hash that matches the file. | MANIFEST | C: `sha256sum tests/fixtures/values.tsv` and compare |
| D7.4 | The fixture rows alone do not cover every function, type and reading. Only round_decimals has f32 rows (490). The other fixture groups have f64 rows only, and the writer groups use Exact only. Fresh points (tests/sverif/generated/fresh_points.tsv) cover f64 and f32, Exact and Shortest, for each of the five float functions. Test: `fresh_points_cover_every_function_type_and_reading`, plus the `fresh_*` replay tests. | spec types | C: count by function, type and reading with `awk`; run the named tests |
| D7.5 | The fixture error column holds Overflow rows only for round_decimals (168) and round_significant (88). The other groups have none. Overflow for each function and float type, InvalidInput and Write are tested outside the fixtures. Length is not reachable from a public rounding call. Tests: `overflow_is_reachable_for_each_rounding_function_and_float_type`, `invalid_input_and_write_errors_hold_for_f32_and_f64_writers`, `non_finite_x_is_invalid_input_for_every_function`, `writer_errors_are_reported_at_each_position`. | spec range_notes | C: count rows with an error value per function; run the named tests |
| D7.6 | The fixture rows include ties, carries over a power of 10, zero of both signs, subnormals and the largest finite value. | D3 | C: grep for those args |
| D7.7 | Every tolerance in tests is zero for floats (bit equality) and for text; no `abs_diff`, `epsilon` or `approx` compare appears in a test of the 6 functions. | spec validation (bit for bit) | C: `grep -rn 'epsilon\|abs_diff\|approx\|1e-' tests/ capi/tests/ go/*_test.go python/*/tests/` |
| D7.8 | No test is ignored without a reason: `#[ignore]`, `t.Skip`, `pytest.mark.skip`, `xfail` carry a reason text. | task text D7 | C: grep for each; read each hit |
| D7.9 | Each `test:` file named in the specs exists: tests/decimals.rs, tests/figures.rs, tests/multiple.rs, tests/format.rs. | spec validation fields | C: `ls tests/*.rs` |
| D7.10 | Every spec validation line has a test that does what the line says (for example "4000 pseudo-random values", "extreme precisions do not panic"). SVERIF-2 reads the test names and reports any line with no test. | spec validation | R: `grep -n 'fn ' tests/*.rs` names only |
| D7.11 | Expected values in tests are read from values.tsv or computed by an independent rule in the test (an integer rule for divide_rounded); no test computes the expected value by calling the crate function under test. | task text D7 | R: read each property test's expected side (SVERIF-2 may read tests) |
| D7.12 | Mutation check: a one-line change to the tie rule or to a mode in a scratch copy makes at least one test fail. | field | C: scratch copy under target/sverif-tmp; 7 mutations (one per mode) |
| D7.13 | The gate (tools/gate.sh) exits 0 and its last line is GATE GREEN, with run-local temporary and cache folders. | task text | C: `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh; echo $?` |
| D7.14 | New tests of the checks run under 1 minute each. | standing rules | C: `time` of each command |
| D7.15 | The Go, C, wasm and Python tests use the same fixture file and not a copy. | PLAN.md Fixtures | C: `grep -rn 'values.tsv' capi/tests go python wasm` |

## Count

D1: 17. D2: 21. D3: 27. D4: 21. D5: 29. D6: 13. D7: 15. Total 143 statements.
