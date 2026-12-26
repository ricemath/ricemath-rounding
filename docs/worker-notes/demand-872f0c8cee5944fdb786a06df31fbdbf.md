I will read the verification requirements and existing tests.
I will add the missing property tests and required sample counts.
Expected results will use integer rules or the existing generated points.
I will run the focused Rust tests and the full project gate.
The existing tests omit the named properties and use small samples. I am adding integer reference rules and property grids. D4.17 may have the wrong scale sign; I will retain and test its stated rule.
- 2026-12-26T23:53:57Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-872f0c8cee5944fdb786a06df31fbdbf.md, tests/sverif.rs.
Added the missing property grids, signed integer oracle, tie checks, and second-rounding witnesses. Random panic coverage now has 20 shards of 5000 patterns per type, with every public function called. The focused suite and lint check are running.
