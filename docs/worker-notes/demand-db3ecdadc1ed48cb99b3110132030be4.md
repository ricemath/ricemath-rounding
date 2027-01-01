I will resolve the retained merge conflicts and preserve both API changes.
I will check the existing batch tests and the binding coverage failures.
I will repair missing behavior and run focused tests with the available runner.
The full gate is reserved for merge tests by the task instructions.
Resolved exact-scope union; retained batch bindings in the scalar binding replacement and taught the Python generator to emit batch wrappers.
Focused runner initially selected no Rust tests; retrying with explicit full selection of the named files. Java, C#, and native Python checks are running.
Added regression checks for the generated batch exports, scalar number-form examples, the SIMD page, and documented R omissions.
Existing Rust batch and Python packaging tests passed. Java and C# coverage passed. Corrected generator lint formatting before rerunning expanded checks.
Python lint and strict type checks passed. Exact-number, number-form, wasm generation, and bibliography checks passed.
