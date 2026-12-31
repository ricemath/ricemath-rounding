I will read the plan and repository rules, then reproduce the C page example failure.
I will keep the existing number forms and repair the example or its check at the cause.
I will run focused checks for coverage, integer rejection, fixtures, and documentation.
The full gate is reserved for merge tests under the task execution rules.
The gate selects the first C fence, which is now a number type snippet. I will scope extraction to Complete example and test an earlier snippet.
The old extraction reproduced the compiler errors. Added a Rust regression that executes the gate extraction with earlier C and output fences. mw-test misdetects Cargo arguments; a direct focused Cargo test is running.
The regression failed before the extraction change and passed after it. mw-test --full ran 25 C tests successfully, including form coverage, invalid exact inputs, fixtures, and contracts. Generator and shared language coverage checks passed.
Formatting, workspace Clippy with denied warnings, lint standard v1 with self-test, and Ruff all passed. The C README now shows the float form and its output as well as integer and ratio forms.
