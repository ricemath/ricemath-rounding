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
The fixed text formatter has a documented limit of 18 decimal places.
The port uses integer digit conversion to produce exact text.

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
