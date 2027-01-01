Read PLAN.md and repository rules before changing code.
Reproduce the reported batch API inventory failure with a focused test.
Fix the integration mismatch and run relevant Rust and Node tests.
Do not run the full gate or change generated fixtures.
Reproduced one failed Node inventory test: four batch API names lack Blood page entries. Added the entries and per-name removal checks; next run focused Node and Rust tests.
All eight Node checks pass, including individual batch-name removal checks. The first Rust wrapper invocation collected zero tests; retry with explicit cargo test targets.
