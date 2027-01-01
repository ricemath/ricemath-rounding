Read PLAN.md and repository rules before changing code.
Reproduce the reported batch API inventory failure with a focused test.
Fix the integration mismatch and run relevant Rust and Node tests.
Do not run the full gate or change generated fixtures.
Reproduced one failed Node inventory test: four batch API names lack Blood page entries. Added the entries and per-name removal checks; next run focused Node and Rust tests.
All eight Node checks pass, including individual batch-name removal checks. The first Rust wrapper invocation collected zero tests; retry with explicit cargo test targets.
The wrapper's automatic selection replaces Rust paths; use --full with the two named Rust files to preserve this focused selection. Node regression checks remain green.
Finished: all eight Node tests and all seven focused Rust tests pass. git diff --check passes. The full gate was not run, as instructed. No fixtures or numerical code changed.
