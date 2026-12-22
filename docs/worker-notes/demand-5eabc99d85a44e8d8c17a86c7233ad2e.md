I will add the C library for the existing rounding API.
I will start with export tests, then add the C boundary and header generator.
I will replay the existing fixtures and run the project gate.
I will keep the Rust core and its fixtures unchanged.
- 2026-12-22T20:03:44Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: capi/tests/contract.rs, docs/worker-notes/demand-5eabc99d85a44e8d8c17a86c7233ad2e.md.
The first boundary test failed before the crate existed. The C crate and staged text output are now in place; next I will add header and fixture coverage.
Header generation is written. Clippy rejected a large error value; I reduced its fixed text field without allocation. Fixture replay is being checked against both Rust and oracle results.
Fixture and boundary tests pass, including four concurrent threads. I am splitting unsafe test calls to satisfy lint v1 and adding the C99 smoke program.
- 2026-12-22T20:08:16Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/include/ricemath_rounding.h, capi/src/lib.rs, capi/tests/contract.rs, capi/tests/fixtures.rs, capi/tests/smoke.c, docs/worker-notes/demand-5eabc99d85a44e8d8c17a86c7233ad2e.md, tools/gen_capi.py.
C API documentation now specifies every export, statuses, buffer sizing, and pointer rules. The gate now checks header drift, runs C99 smoke, and builds the exact documentation example.
The gate has passed Rust lint, C lint, ASan/UBSan smoke, header checks, and the documentation output comparison. The full Rust workspace tests are still running.
Final result: tools/gate.sh exited 0 and ended with GATE GREEN. All 11 exports, fixture replay, unchanged error outputs, four threads, C99 smoke with sanitizers, and the documentation example passed. The Rust core and fixtures are unchanged.
