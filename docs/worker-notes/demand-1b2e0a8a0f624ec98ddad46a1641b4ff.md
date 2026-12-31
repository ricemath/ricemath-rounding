I will read the project rules and the named failing documentation test.
I will reproduce the focused failure and fix its cause within this task.
I will run focused checks through the available test runner.
The full gate is reserved for merge tests by the task instruction.
The guide helper invokes rustc without the num_core dependency. The first runner form selected no tests; I am selecting the Cargo integration target directly.
Changed the guide helper to an isolated offline Cargo build and passed dependency paths to both rustc consumers. Formatting found one wrapped expression; it is fixed. I am checking all four guide tests.
The focused runner accepts the target but keeps collecting zero tests. I am resolving its filter syntax before claiming a test pass.
Clippy passed for doc_examples. The runner replaces Rust selections with its affected-file list; I disabled that selection for this invocation and kept the single named Rust target.
The focused test reproduced a second issue: this Cargo version uses per-crate artifact folders. Added dependency discovery for both Cargo layouts, without changing the guides or runtime library.
All four guide tests pass in 3.79 seconds, including both wrong-result assertions. The focused Clippy check and formatting check pass. Adjacent documentation checks are in progress.
Finished: four guide tests and three adjacent documentation tests pass. Clippy, formatting, and diff whitespace checks pass. The full gate was not run, as required by the task.
