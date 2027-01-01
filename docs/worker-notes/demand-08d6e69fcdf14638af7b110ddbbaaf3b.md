Read the repository plan and rules before changing the Blood benchmark files.
Check the required installed compiler and its offline guides first.
If the compiler is available, add benchmarks and focused compile checks, then measure in a temporary copy.
Keep the library unchanged and report any required tool that is missing.
The required compiler and guides are available; existing focused Node checks pass. Added failing benchmark tests, then the 11-function suite and compile-only gate call. Next compile in a temporary work copy and measure there.
All eight focused Node tests pass after the compile-only benchmark integration. A first manual compiler call used the repository root and found no Blood workspace; reran from the temporary Blood workspace. REST API recording is prohibited by the project rules, so no API access is attempted.
The compiler rejected redundant u64-to-u64 conversions in three benchmarks. Removed those conversions; this was a source error, not a compiler fault. Running the focused native Blood gate runner now before collecting baseline timings.
Both workspace and explicit bench checks compile successfully. The native runner is executing fresh existing tests; the temporary benchmark copy is compiling the baseline harness. No library source has changed.
Fresh Blood tests passed all 37 cases. Lint rejected catch-all benchmark handlers; replaced them with exhaustive named error variants. The measurement cache initially sat inside the temporary workspace; moved it to its parent as the compiler requires. Rerunning native checks and baseline collection.
The focused native runner passes: 37 fresh Blood tests, zero lint findings, the page example, 91186 replay lines, and all three corruption rejections. Rust reference coverage also passes. Repeating baseline runs after the native runner has finished, then profiling the costly multiple and scientific-format paths.
