I will add the C library for the existing rounding API.
I will start with export tests, then add the C boundary and header generator.
I will replay the existing fixtures and run the project gate.
I will keep the Rust core and its fixtures unchanged.
- 2026-12-22T20:03:44Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: capi/tests/contract.rs, docs/worker-notes/demand-5eabc99d85a44e8d8c17a86c7233ad2e.md.
The first boundary test failed before the crate existed. The C crate and staged text output are now in place; next I will add header and fixture coverage.
Header generation is written. Clippy rejected a large error value; I reduced its fixed text field without allocation. Fixture replay is being checked against both Rust and oracle results.
Fixture and boundary tests pass, including four concurrent threads. I am splitting unsafe test calls to satisfy lint v1 and adding the C99 smoke program.
