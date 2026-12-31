I will read the plan and repository rules, then reproduce the C page example failure.
I will keep the existing number forms and repair the example or its check at the cause.
I will run focused checks for coverage, integer rejection, fixtures, and documentation.
The full gate is reserved for merge tests under the task execution rules.
The gate selects the first C fence, which is now a number type snippet. I will scope extraction to Complete example and test an earlier snippet.
The old extraction reproduced the compiler errors. Added a Rust regression that executes the gate extraction with earlier C and output fences. mw-test misdetects Cargo arguments; a direct focused Cargo test is running.
The regression failed before the extraction change and passed after it. mw-test --full ran 25 C tests successfully, including form coverage, invalid exact inputs, fixtures, and contracts. Generator and shared language coverage checks passed.
Formatting, workspace Clippy with denied warnings, lint standard v1 with self-test, and Ruff all passed. The C README now shows the float form and its output as well as integer and ratio forms.
The published complete C example compiled, printed 2.68, and matched its expected output. API name, Rust number form, wasm, PHP, Kotlin, and shared language coverage checks passed. Added direct ratio-input checks for 2^53 + 1; Swift coverage and final focused reruns are in progress.
The added direct ratio test found a real gap: {2^53 + 1, 1} silently rounded while the i64 form refused it. I will fix generated C ratio input validation and rerun the focused tests.
Generated ratio wrappers now reject unrepresentable integral ratios before conversion. Swift coverage also found missing page reasons for the two deferred C forms; I will add those reasons and rerun its focused coverage tests.
The direct ratio rejection fix passed C forms, fixtures, contracts, and example regression tests. Added checks for scaled and negative integers and reduced ratios that remain valid. Added Swift page reasons. The final format check found one wrapped assertion; formatted it and reran the check.
Complete: C example selection, integer ratio validation, and Swift page coverage are fixed. Focused C tests, 26698-point C smoke replay, published example output, language coverage, generators, formatting, Clippy, lint with self-test, Ruff, and diff whitespace checks passed. The full gate remains for merge tests as required.
