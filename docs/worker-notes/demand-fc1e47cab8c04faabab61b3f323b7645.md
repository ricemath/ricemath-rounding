Plan: add release-ci.yml and wheels.yml calling the shared workflows at cf8d8115, add .gitattributes, add a Rust test.
No publish job existed in wheels.yml (no workflow files existed): none added. Publishing is a separate owner step.
Steps 4, 5, 6: no Python-dependent Rust tests, no i8 C-string code, no macos-13/14 found.
