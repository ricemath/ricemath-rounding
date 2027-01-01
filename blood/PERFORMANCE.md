# Blood performance baseline

These measurements precede any change to the library implementation.
They describe fixed inputs, not all possible rounding inputs.
The benchmark package is a local development tool. Never publish it.
It has no foreign interface or host capability.

## Environment

- Compiler: `blood 0.0.25 (store vintage #e480e909)`.
- Operating system: Ubuntu 26.04.1 LTS.
- Processor architecture: x86_64. The profiler reports CPU `intel-f6m79`.
- Optimization: the benchmark runner reports `-O3`. Overflow checks stay enabled.
- All measurements use the same computer and the same source.
- Library source SHA-256: `ccbdf96486cedc976d42d0533c57de112313de83edd03ffbdc7e0a7bbd68f62d`.

To calculate this identity, sort the direct `blood/rounding/*.blood` paths.
For each path, append its file name, a zero byte, and its complete bytes to SHA-256.
This includes the library tests. No library source changed for these measurements.

## Coverage and inputs

Every public computing function has a benchmark. None is omitted.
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
