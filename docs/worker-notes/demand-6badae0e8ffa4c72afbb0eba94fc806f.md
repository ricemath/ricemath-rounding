Read the repository plan and source rules before implementation.
Check the C header, existing bindings, and the Java toolchain.
Add Java calls, plain Java tests, and the user page within the task scope.
Run focused tests and the project gate to verify the change.
The header has 11 exports and no callbacks or slices. Java 25 can compile release 22; start with header coverage and fixture replay tests.
- 2026-12-23T10:21:42Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-6badae0e8ffa4c72afbb0eba94fc806f.md, java/src/test/java/com/ricemath/rounding/ReplayTest.java.
The first replay test fails because the Java API is absent, as expected. Added the loader and error type; now implement all overloads and check strict compilation.
All 12831 fixture rows pass with exact numeric comparison, signed zeros, C errors, and four concurrent callers. Strict Java compilation passes; finish Javadoc field descriptions and loader subprocess checks.
Strict compilation, warning-free Javadoc, and isolated loader tests now pass. Added the Java page, language links, release note, and mandatory Java gate checks including the page example.
The gate reached Java successfully. Added an independent C reference for float text overloads, since the stored text fixtures use double; also verify unsigned count boundaries and exact public signatures.
The expanded replay passes, including 588 C-produced float text results, maximum unsigned precision, and invalid unsigned inputs. Finish review and rerun the gate against the final files.
Reviewed final layouts, call lifetimes, loader precedence, and page examples. The first full gate ended GATE GREEN; the final gate now includes the added C reference checks.
The final gate passed strict Java compilation, Javadoc, all fixture and C-reference comparisons, loader checks, and the compiled user example. Existing binding and Rust checks are still running.
Complete: the final tools/gate.sh exited 0 with GATE GREEN. Java coverage, 12831 fixtures, 588 C float text results, errors, four threads, loader cases, Javadoc, and the user example all passed.
