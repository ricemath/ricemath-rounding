Plan: add cobol/ (copybook, README, tests: fixture replay in GnuCOBOL + small C helper for strtod/bit compare), gate step after Fortran, Languages lines.
cobc 3.2.0 is installed. No tools/check_pages.py and no under-construction.md exist: write page only.
replay.cob passes 12831 rows; f32 needs shim (cobc passes COMP-1 as double). Next: contract.cob, example, README, gate, changelog.
- 2026-12-24T19:06:56Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: CHANGELOG.md, README.md, cobol/README.md, cobol/copy/RMCONST.cpy, cobol/copy/RMDETAIL.cpy, cobol/examples/example.cob, cobol/src/rmcobol.c, cobol/tests/contract.cob, cobol/tests/helper.c, cobol/tests/replay.cob, csharp/README.md, docs/c-api.md.
