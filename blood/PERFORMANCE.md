# Blood performance measurements

This page records the original baseline and the measured implementation changes.
The first measurement table precedes the implementation changes.
The comparison table records two runs per version on one computer.
These measurements describe fixed inputs, not all possible rounding inputs.
The benchmark package is a local development tool. Never publish it.
It has no foreign interface or host capability.

## Environment

- Compiler: `blood 0.0.25 (store vintage #e480e909)`.
- Operating system: Ubuntu 26.04.1 LTS.
- Processor architecture: x86_64. The profiler reports CPU `intel-f6m79`.
- Optimization: the benchmark runner reports `-O3`. Overflow checks stay enabled.
- The recorded baseline and comparison runs use the same computer.
- Each version has at least two runs. Source changes are listed below.
- Original baseline library source SHA-256: `ccbdf96486cedc976d42d0533c57de112313de83edd03ffbdc7e0a7bbd68f62d`.

To calculate this identity, sort the direct `blood/rounding/*.blood` paths.
For each path, append its file name, a zero byte, and its complete bytes to SHA-256.
This includes the library tests. The identity applies to the original baseline.
The first table uses that source without changes.

## Coverage and inputs

Every public computing function has a benchmark. None is omitted.
There are 11 benchmarks, below the cap of 40.
The suite includes the f64 and f32 rounding and formatting forms and integer division.
Types, constants and the writer trait are not separate computations.
Inputs come from `INPUTS`, `MULTIPLE_INPUTS` and `DIVISION_INPUTS` in
`examples/blood_table.rs`:

- Decimal rounding: 2.675, two decimal places.
- Significant rounding: 2.675, two significant figures.
- Multiple rounding: 0.3, step 0.05.
- Integer division: 7 divided by 2.
- Fixed and scientific formatting: 2.675, two decimal places.

Every call uses HalfEven. Every float call uses Exact reading.
The f32 forms use f32 literals. Inputs pass through `black_box()`.
Numeric result bits feed a wrapping sum. Every output character feeds that sum for writers.
The returned sum keeps each result alive. A named error returns zero.
Formatting includes construction and disposal of a string for each iteration.
These inputs exercise ordinary successful calls. They do not measure error paths,
Shortest reading, extreme exponents or long output buffers.
The existing replay and library tests retain those correctness checks.

## Commands

Copy `blood/` to a temporary work directory. Exclude `.blood/` stores.
Run from that copy's Blood workspace. Keep its cache outside the workspace,
under the same temporary work directory. Keep generated artifacts there.
Use these limits for every compiler call, including guide and help commands:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
export XDG_CACHE_HOME=/tmp/rounding-blood-measure/cache
nice -n 10 blood --version
nice -n 10 blood check bench
nice -n 10 blood bench --save before
nice -n 10 blood bench --save before-repeat
nice -n 10 blood profile bench.main --release --lines --alloc --runs 2 --limit 12
```

Use an available temporary directory in place of the example cache path.
The two saved benchmark runs use the runner's default sampling settings.
Run them after correctness checks finish. An earlier exploratory run overlapped
correctness checks and is excluded from the table below.
Do not put `.blood/bench/*.jsonl` or profiler artifacts in the repository.
The gate only checks the benchmark package. It never runs or times benchmarks.

## Repeated baseline measurements

All times are nanoseconds per iteration. Each row gives both independent runs.
The range spans the two medians. Variation is `(maximum - minimum) / minimum`.
Report the range whenever variation exceeds 10 percent. Ranges are shown for
all rows to keep the comparison clear. Peak RSS was 2.1 MiB for every benchmark.

| Function | Run 1 median | Run 2 median | Median range | Run 1 p95 | Run 2 p95 |
|---|---:|---:|---:|---:|---:|
| divide_rounded | 470.0 | 449.5 | 449.5–470.0 | 491.2 | 532.1 |
| round_decimals | 5074.0 | 6251.1 | 5074.0–6251.1 | 6210.7 | 9210.5 |
| round_decimals_f32 | 1488.2 | 2009.7 | 1488.2–2009.7 | 2163.6 | 2264.6 |
| round_significant | 4773.8 | 5951.5 | 4773.8–5951.5 | 6060.0 | 6466.5 |
| round_significant_f32 | 1876.0 | 1620.5 | 1620.5–1876.0 | 2338.1 | 1845.4 |
| round_to_multiple | 16041 | 12933 | 12933–16041 | 21691 | 14394 |
| round_to_multiple_f32 | 14400 | 11761 | 11761–14400 | 16589 | 12396 |
| write_fixed | 6353.9 | 6606.4 | 6353.9–6606.4 | 8056.7 | 8110.7 |
| write_fixed_f32 | 2153.8 | 3195.0 | 2153.8–3195.0 | 2739.9 | 3247.9 |
| write_scientific | 7751.0 | 7413.3 | 7413.3–7751.0 | 8730.1 | 8859.1 |
| write_scientific_f32 | 2907.6 | 1659.1 | 1659.1–2907.6 | 3888.2 | 2475.2 |

Only division, fixed f64 formatting and scientific f64 formatting stay within
10 percent across these runs. These results do not justify small speed claims.
Multiple rounding is the slowest operation in both runs.

## Profiling findings

For the profile command, add this complete temporary entry to `bench/profile.blood`.
The benchmark package manifest needs no change. Do not retain the entry in the repository.

```blood
namespace bench

pub fn main() {
    let acc = 0u64
    for _ in 0..10000 {
        let value = ricemath_rounding.round_to_multiple(0.3f64.black_box(), 0.05, .HalfEven, .Exact) catch { _ => { return } }
        acc = acc.wrapping_add(value.to_bits().black_box())
        let out = ""
        ricemath_rounding.write_scientific(2.675f64.black_box(), 2, .HalfEven, .Exact, mut out) catch { _ => { return } }
        for byte in out.chars() { acc = acc.wrapping_add(byte.to_u64().black_box()) }
    }
    let _ = acc.black_box()
}
```

The instrumented run reports 167.39 ms (median of two runs after one warm-up).
It reports 50,000 allocations, 2.5 MiB allocated and zero buffer copies:

| Runtime allocation site | Count | Bytes reported |
|---|---:|---:|
| `multiple_text`, `rounding/multiple.blood:176` | 30,000 | 1.6 MiB |
| `exact_text`, `rounding/decimals.blood:54` | 20,000 | 937.5 KiB |

The entry calls each operation 10,000 times. Allocation costs therefore warrant
inspection in multiple text conversion and exact digit conversion.
The static report shows a 4096-byte frame, 238 spills and 23 traps in the inlined entry.
These static counts are not sampled time costs for individual library functions.

Line sampling is unavailable: `perf` cannot record with `kernel.perf_event_paranoid=4`.
The profile command exits 1 but still emits allocation instrumentation and static findings.
No sampled per-line timing or hardware instruction counts are available.
See the reproducible environment limitation in `COMPILER-BUGS.md`.
Do not infer a per-line time distribution from allocation counts.

## Measured implementation improvements

The predecessor row is `ROUNDING-BLOOD-4-FASTER-CODE-WITH-BLOOD-FEATURES-1`.
Its recorded library identity matches the assigned original baseline source:
`ccbdf96486cedc976d42d0533c57de112313de83edd03ffbdc7e0a7bbd68f62d`.
The temporary predecessor baseline was unavailable, so it was recreated before edits.
Task-service lookup by ID was not run: this packet forbids REST API access.
The local source identity and fresh replay establish the available baseline evidence.

All runs use the environment and compiler stated above, on the same computer.
All timed versions use one temporary workspace and one cache outside that workspace.
The baseline source, reserve-only source and final source are copied into that workspace.
Benchmark source, inputs, black boxes, checksums and comparison workloads stay unchanged.
Each saved measurement uses the default sampling settings.
Earlier runs that overlapped correctness checks are excluded from the table below.
The table uses the last complete record of each saved tag.
The runner appends records when a tag is reused.
No test or compiler job runs concurrently with these retained timing samples.

### Separate changes

1. Reserve the complete multiple text capacity before appending digits and exponent.
   The existing integer digit generation and float parse order stay unchanged.
   The capacity includes the nonempty digit count, `e` and the signed exponent length.
   This removes growth allocations in the measured `multiple_text` allocation site.
2. Change the private `Big.mul_pow` signature from `-> bool` to `fails { Error }`.
   Propagate capacity failures with `?` at its callers.
   Keep the same integer operations, capacity checks and public overflow error.
   This change expresses failure through Blood effects and keeps exclusive `mut` borrows.
   No public signature changes. No public-name or consumer update is needed.

The first new test traps with `heap_budget_exceeded` on the unchanged implementation.
The second new test rejects the old Boolean signature because that call does not fail.
Both pass after their corresponding implementation change.
The second test checks a zero power and a power that exceeds integer capacity.
Existing boundary tests still cover both readings, float widths, signed zero,
subnormals, largest finite values, invalid inputs and public overflow errors.

### Repeated timing results

Times are ns per iteration. Each pair shows both independent medians.
Every range spans the pair; this also reports every variation above 10 percent.
Reserve means the capacity change alone. After also includes the private effect change.

| Function | Before pair | Before range | Reserve pair | Reserve range | After pair | After range |
|---|---:|---:|---:|---:|---:|---:|
| divide_rounded | 425.3, 414.8 | 414.8–425.3 | 304.0, 449.0 | 304.0–449.0 | 243.1, 305.7 | 243.1–305.7 |
| round_decimals | 6060.5, 7045.6 | 6060.5–7045.6 | 6083.9, 7624.7 | 6083.9–7624.7 | 5095.9, 7765.6 | 5095.9–7765.6 |
| round_decimals_f32 | 1352.3, 2752.6 | 1352.3–2752.6 | 1698.2, 2150.6 | 1698.2–2150.6 | 1326.0, 2120.5 | 1326.0–2120.5 |
| round_significant | 5161.7, 5939.5 | 5161.7–5939.5 | 6009.9, 6184.7 | 6009.9–6184.7 | 7266.2, 6167.4 | 6167.4–7266.2 |
| round_significant_f32 | 1374.1, 1692.8 | 1374.1–1692.8 | 1661.2, 1666.9 | 1661.2–1666.9 | 1689.7, 1820.8 | 1689.7–1820.8 |
| round_to_multiple | 9576.2, 10268.4 | 9576.2–10268.4 | 9352.6, 12034.4 | 9352.6–12034.4 | 12066.4, 9988.7 | 9988.7–12066.4 |
| round_to_multiple_f32 | 9960.1, 10208.5 | 9960.1–10208.5 | 14042.9, 9723.1 | 9723.1–14042.9 | 9300.9, 22596.7 | 9300.9–22596.7 |
| write_fixed | 9989.4, 5337.7 | 5337.7–9989.4 | 7550.6, 4605.8 | 4605.8–7550.6 | 6174.5, 7867.3 | 6174.5–7867.3 |
| write_fixed_f32 | 3539.5, 1354.7 | 1354.7–3539.5 | 1806.0, 1343.0 | 1343.0–1806.0 | 1712.5, 1357.7 | 1357.7–1712.5 |
| write_scientific | 4658.5, 6720.5 | 4658.5–6720.5 | 5926.0, 5869.5 | 5869.5–5926.0 | 4637.5, 7558.0 | 4637.5–7558.0 |
| write_scientific_f32 | 4007.8, 2465.2 | 2465.2–4007.8 | 1908.4, 2773.0 | 1908.4–2773.0 | 3156.9, 2304.3 | 2304.3–3156.9 |

These timings do not establish a repeatable wall-time gain.
The multiple f64 ranges overlap across all three versions.
The final multiple f32 range is much wider than its baseline range.
Even unchanged functions have large timing variation.
Do not report a speed-up from the instrumented profile wall times below.

Keep the capacity change for its deterministic allocation reduction, not a timing claim.
Both repeated benchmark runs report the same allocation counts and bytes per call:

| Multiple form | Before allocations / bytes | Reserve allocations / bytes | After allocations / bytes |
|---|---:|---:|---:|
| round_to_multiple | 3 / 168 | 1 / 72 | 1 / 72 |
| round_to_multiple_f32 | 3 / 168 | 1 / 72 | 1 / 72 |

This is a reduction of two allocations per multiple call (66.7 percent)
and 96 allocated bytes per call (57.1 percent), with zero buffer copies throughout.
Unlike the timing differences, these repeated allocation counts have no observed noise.
The new allocation-budget test enforces at most one allocation for the measured f64 case.

The private effect change is retained for clear failure propagation.
It has no measured allocation cost and no claimed speed benefit.
Its f64 timing range is 9988.7–12066.4 ns against 9352.6–12034.4 ns for reserve alone.
Its f32 range is 9300.9–22596.7 ns against 9723.1–14042.9 ns for reserve alone.
The larger upper bounds are reported rather than hidden as clarity-related regressions.
The observed noise does not isolate the effect change as their cause.

### Profile and unsuccessful measurements

The same temporary profile entry shown above was used at each stage.
The baseline instrumentation reports 50,000 allocations and 2.5 MiB allocated.
Reserve alone and the final implementation each report 30,000 allocations and 1.6 MiB.
The multiple site falls from 30,000 allocations to 10,000 for 10,000 calls.
The unchanged `exact_text` site stays at 20,000 allocations and 937.5 KiB.
Buffer copies remain zero.
Instrumented two-run median wall times are 232.84 ms before, 214.56 ms for reserve
and 214.44 ms after. These are profile results, not evidence of a benchmark speed gain.
Line sampling still fails with the recorded perf-event restriction.
No per-line timing claim is made.

Both `blood bench --compare before` attempts report `CHECKSUM_MISMATCH`.
Their benchmark sums depend on adaptive iteration counts, including unchanged functions.
A combined `--compare before --save TAG` refuses before saving the new tag.
The workaround is separate repeated `--save` calls with unchanged benchmark code.
See `COMPILER-BUGS.md`, section **Adaptive benchmark checksum refusal**, for the complete
small reproduction, commands, messages, environment and workaround.
No successful checksum comparison or wall-time speed gain is claimed.
No other speculative speed change was kept.

Final measurement commands, with the limits and environment stated above:

```sh
nice -n 10 blood bench --compare before
nice -n 10 blood bench --save after
nice -n 10 blood bench --save after-repeat
nice -n 10 blood profile bench.main --release --lines --alloc --runs 2 --limit 2
```

The comparison refusal is documented; the separate saves complete successfully.
The profile emits allocation data and exits 1 for unavailable line sampling.

### Fidelity, consumers and scope

The original baseline Blood step executes 37 tests and compares 91,186 Rust table rows.
After reserve it executes 38 tests; after effects it executes 39 tests.
Each implementation stage compares the same 91,186 rows bit for bit.
All stages reject the three corrupt tables and pass the public-name and example checks.
Final lint reports zero findings. Both added tests pass separately in 3.04 s and 2.30 s,
including compiler startup. The existing Node gate tests also pass through `mw-test`.
The Blood step runs manually; the whole project gate is not run in this task.

The public API, user page, example, replay and benchmark source stay unchanged.
No `Not ported` line is added. No foreign interface or library link is added.
The joined change log records the private signature change.
No task-service, whole-board or logfile read is used. The Petri net is unchanged.
Only the multiple implementation is revised. Decimal, significant, formatting,
mode, error and wide-integer implementations are untouched by this task.
The other measured allocation site, `exact_text`, remains a future tuning candidate.
The combined task diff remains below 3000 changed lines, 3000 added lines,
30 files and 30 new files, including the merged benchmark prerequisite.

## Final integration checks

Run these commands from the repository root after the parts join.
The Node tests do not start Blood. They check isolated foreign declarations,
foreign dependencies, missing tools, benchmark coverage and gate commands.
The runner then starts Blood with the required limits. It creates the Rust
reference table outside the Blood workspace and reads that table as text.

```sh
python3 -I tools/parts.py --write
mw-test tools/blood_gate.test.mjs
node tools/blood_gate.mjs
```

The runner checks all packages and checks `bench` explicitly.
It runs fresh tests, lint, the page example and the bit-for-bit Rust replay.
It must reject a removed row, a duplicate row and a changed result bit.
It does not run a benchmark or set a benchmark time limit.
It does not build a C library or set a foreign library path for Blood.

If a repair changes measured code, repeat the measurements in a work copy.
First use the unchanged baseline source and save `before` and `before-repeat`.
Then copy the repaired source into the same workspace. Run the compare command,
then save `after` and `after-repeat` separately. Use the limits above for each call.
Run the tests and replay after each kind of repair. Keep all correctness cases.
The known checksum refusal still needs the separate-save workaround above.

The separate gate review must run `tools/gate.sh` on Blood 0.0.25.
Only an exit status of zero with `GATE GREEN` as its last line proves the full gate.
A focused check or manual Blood step does not prove that result.
The final manual run on Blood 0.0.25 passed 39 fresh tests and zero lint findings.
It compared 91,186 lines and rejected all three corrupt tables.
The eight Node gate tests, generator checks, page checks and language lint checks passed.
The workspace test run and the full gate remain for the separate merge review.
This documentation repair changes no measured code, so it needs no new timing runs.

Predecessor task-service verification remains unavailable under the REST restriction.
The recorded source identity and replay counts do not replace that service check.
