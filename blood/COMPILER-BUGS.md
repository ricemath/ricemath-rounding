# Blood compiler faults

This file records compiler faults found by this port.
Blood developers can use each section to reproduce a fault.

Each fault section must have these parts:

- Minimal complete source.
- Complete package.blood.
- Exact commands.
- Output from blood --version.
- Operating system and version.
- Architecture.
- Expected output.
- Complete actual messages.
- Workaround.
- Notes on attempts and sizes.

One suspected compiler fault has a minimal case below.
The port uses integer digit conversion to produce exact text.
The text formatters accept up to 1100 decimal places, as in Rust.

## Cross-file method lookup on a private type

Minimal complete source in `a.blood`:

```blood
namespace repro
priv struct Number { value: u64 = 1 }
fn Number.get(n: Number) -> u64 { n.value }
fn make() -> Number { Number {} }
```

Complete source in `b_tests.blood`:

```blood
namespace repro
test "cross file method" { let n = make(); assert n.get() == 1 }
```

Complete `package.blood`:

```blood
Package { name: "repro", caps: [] }
```

Exact commands from a separate folder that contains those three files:

```sh
ulimit -v 8388608
XDG_CACHE_HOME=/tmp/blood-rounding-repro-cache BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
XDG_CACHE_HOME=/tmp/blood-rounding-repro-cache BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood test
```

Version output:

```text
blood 0.0.25 (store vintage #e480e909)
```

Operating system: Ubuntu 26.04.1 LTS. Architecture: x86_64.
Expected output: one test passes. The method has public visibility.
Actual messages are listed below.

```text
query-v2 test scope=workspace
repro.cross file method (depth 0, Direct) unprepared
refused repro.cross file method: [check] rejected dot_call: no method `.get` on `repro.Number` (repro.cross file method) at b_tests.blood:2:51 (expr 4)
 --> b_tests.blood:2:51
  |
2 | test "cross file method" { let n = make(); assert n.get() == 1 }
listed=0 picked=1 executed=0 passed=0 failed=0 skipped=0 refused=1
```

Workaround: call `Number.get(n)` explicitly.
The port uses explicit calls for cross-file digit helpers.
The small case has six source lines and one manifest line.
The original case had five library source files and four test source files.
No memory limit was reached. No foreign code is needed.
The failing case stays outside the port workspace.

## Line sampling unavailable with restricted perf events

This is an environment limitation. It is not evidence of a compiler defect.
A small standalone package reproduces it without the rounding library.

Minimal complete source in `main.blood`:

```blood
namespace profile_repro

pub fn main() {
    let acc = 0u64
    for i in 0..1000000 { acc = acc.wrapping_add(i.black_box()) }
    let _ = acc.black_box()
}
```

Complete `package.blood`:

```blood
Package { name: "profile_repro", caps: [] }
```

Exact commands from the folder with those two files:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
export XDG_CACHE_HOME=/tmp/rounding-blood-measure/cache
nice -n 10 blood --version
nice -n 10 blood profile profile_repro.main --release --lines --runs 2 --limit 1
```

The cache path must be outside the package. Use an available temporary folder.
Version output: `blood 0.0.25 (store vintage #e480e909)`.
Operating system: Ubuntu 26.04.1 LTS. Architecture: x86_64.
Expected output: a sampled per-line time report and exit status zero.
Actual exit status: 1. Complete actual profile messages:

```text
profile profile_repro.main  cpu=intel-f6m79  mode=release  def=3fbdc904  std=default (ok)
profiler_unavailable: perf record exited with status 255: Missing support for build id in kernel mmap events. (kernel.perf_event_paranoid=4); tried --all-user --user-callchains and cpu-clock:u; run `sudo sysctl kernel.perf_event_paranoid=1` (or `-1` for kernel stacks), install with `apt install linux-tools-common linux-tools-$(uname -r)` (or `dnf install perf`; on WSL 2, use `linux-tools-generic` or build `perf` from the WSL 2 kernel), or build libprof.so (not bundled in releases) from a Blood source checkout with `sh tools/prof/build.sh` (set PROF_DIR=<checkout>/target/prof; searched in PROF_DIR, next to blood, and target/prof/libprof.so) for --sampler=sigprof
run (med of 2 +1w): wall 1.91ms  rss 1.5MiB  text 55.9KiB  stripped 90.8KiB  load 86.80/88
pmu: insns n/a  cycles n/a  ipc n/a  br-miss n/a  l1d n/a  dtlb n/a  llc n/a
stalls & mem: fe n/a  be n/a  stlf n/a  allocs 0  buf-copies 0  regime=UNKNOWN

STATIC FUNCTIONS (top 1 of 1, objdump=/usr/bin/llvm-objdump-21)
  1210B  vec=1B  frame=0B  spills=1  traps=10  std.rt.rt_lossy_decode

FINDINGS (1 total, 31 objects)
 1. LoopTrap std.rt.arena_grow (std/rt/arena.blood) count=15: surviving trap/bounds_check call in machine code (15)
    fix: slice src[start..end] once before loop or add requires bound
```

Workaround: benchmark medians and allocation instrumentation still work.
The rounding profile with `--lines --alloc` reports runtime allocation sites,
but emits the same sampling refusal and exits 1. Its findings are in `PERFORMANCE.md`.
There is no available workaround for sampled line times in this environment.
No compiler, tool installation or kernel setting was changed.
No foreign code was added to the Blood workspace.

Attempts and sizes: the original temporary entry has 16 lines and calls
multiple rounding and scientific formatting 10,000 times each.
The standalone case has seven source lines and one manifest line.
Both reproduce the same perf refusal. The memory limit was not reached.
Existing library, replay and rejection checks stay enabled.

## Adaptive benchmark checksum refusal

This is a suspected benchmark comparison fault, not a result-bit mismatch.
The runner compares accumulated sums across different iteration counts.

Minimal complete `bench.blood`:

```blood
namespace counter

pub fn bench_count(mut b: std.perf.Bencher) -> u64 {
    let acc = 0u64
    while b.step() { acc = acc.wrapping_add(1u64.black_box()) }
    acc
}
```

Complete `package.blood`:

```blood
Package { name: "counter", caps: [] }
```

Exact commands from the separate folder containing those files:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
export XDG_CACHE_HOME=/tmp/rounding-blood-improve/cache
nice -n 10 blood --version
nice -n 10 blood bench --samples 3 --min-ms 1 --save counter-before
nice -n 10 blood bench --samples 3 --min-ms 20 --compare counter-before
```

Version: `blood 0.0.25 (store vintage #e480e909)`.
Operating system: Ubuntu 26.04.1 LTS. Architecture: x86_64.
Expected: compare timing for the same increment workload, allowing different run lengths.
Actual complete messages:

```text
blood 0.0.25 (store vintage #e480e909)
name                 median ns/iter  p95 ns/iter  peak RSS
----------------------------------------------------------
counter.bench_count            2.92         2.93   2.1 MiB
bench: 1 benchmark (-O3)
saved baseline: .blood/bench/counter-before.jsonl
name                 median ns/iter  p95 ns/iter  peak RSS
----------------------------------------------------------
counter.bench_count            2.63         3.63   2.1 MiB
bench: 1 benchmark (-O3)
CHECKSUM_MISMATCH counter.bench_count baseline expected=1037653 got=33379669
```

Workaround: run `blood bench --save` separately for each timing sample.
Keep the existing benchmark inputs and accumulated result workload intact.
Use allocation instrumentation for the retained memory improvement.
Use the independent Rust text replay for all result-bit comparisons.
Do not treat a failed checksum comparison as a successful speed comparison.

Attempts and sizes: the standalone case has seven source lines and one manifest.
Different minimum durations force the iteration-count difference in the small case.
The unchanged rounding benchmarks also report this refusal with default settings.
The original comparison has eleven benchmarks and unchanged benchmark source.
Both reserve-only and final comparisons were attempted before separate saves.
No failing source was added to the workspace. No compiler setting was changed.
