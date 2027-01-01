Status: draft for the owner. Not posted.

Before a post, the owner checks:

- The repository is public.
- The tag or commit of the install line exists. No tag for the Blood package exists yet (`git tag -l` shows only `py-v0.1.0`), so the install line needs a full commit.
- The rules of each venue were read again on the day of the post.
- The Blood version of the text is still the tested one (0.0.25, see `blood --version`).
- Each item of the replay claim in the proof list below is confirmed by the owner (see the note there).

Nothing was posted, sent or submitted in this run. No account was made, no login was made, and no issue, discussion or pull request was opened.

## Venues

These pages were not read in this run. The run had no web access, so no link, rule, account need or form below is a fact from a page. Each venue is marked `not read in this run`. The compiler (`blood guide packages`) and this repository name no news place for Blood packages. No general place for news of programming languages is added, because no page of the Blood project names one.

### 1. Blood project repository

- Name: Blood project repository.
- Link: https://github.com/anomalyco/blood (the address given by the owner for this task).
- What it is: the source repository of the Blood compiler.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form (length, title, tags): not read in this run.
- Date read: not read in this run.

### 2. Blood project discussions

- Name: discussions of the Blood project repository.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form (length, title, tags): not read in this run.
- Date read: not read in this run.

### 3. Blood chat or forum

- Name: a chat or forum of Blood, if the Blood project names one.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form (length, title, tags): not read in this run.
- Date read: not read in this run.

### 4. Blood package list

- Name: the list of packages of Blood, if the Blood project keeps one.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form (length, title, tags): not read in this run.
- Date read: not read in this run.

## Texts

### Short text (280 characters or fewer)

Round decimal numbers with a rule you choose, from Blood. ricemath-rounding is a native Blood package: no C code, no capabilities. Eleven public functions are ported; batch and ratio forms are not. Tested with Blood 0.0.25. Blood is pre-alpha. Licence: MIT or Apache-2.0. Add it: blood pkg add github:ricemath/ricemath-rounding@TAG-OR-COMMIT --path blood/rounding

### One paragraph

ricemath-rounding is a package that rounds decimal numbers with a rule you choose. It is a native Blood package: it is written in Blood, calls no C library and no Rust library, and declares `caps: []`, so it needs no host access. Eleven public functions are ported, six names with an f32 form for five of them. The batch functions, the `_ratio`, `_i64`, `_u` and `_propagate` forms, and several named types are not ported. The package is tested with Blood 0.0.25. Blood is pre-alpha, and this package is young, so expect changes. Licence: MIT or Apache-2.0. Add it with blood pkg add github:ricemath/ricemath-rounding@TAG-OR-COMMIT --path blood/rounding. Report faults in the repository at https://github.com/ricemath/ricemath-rounding.

### Long text

Title: ricemath-rounding: decimal rounding for Blood, a native package

ricemath-rounding rounds decimal numbers with a rule you choose. Use it for a price, a lab value, a measurement, or a count that must be split. It can round to a number of decimal places, to a number of significant figures, or to the nearest multiple of a step. It can also divide two whole numbers and round the quotient. You pick one of the modes HalfEven, HalfUp, HalfDown, Up, Down, Ceiling or Floor, and one of two readings: the exact binary value, or the shortest decimal text that gives the same float.

This package is a native Blood port. It is written in Blood. It has no C code, calls no C library and no Rust library, and declares `caps: []`, so it needs no host access.

Each ported function gives the same bits as the Rust library in the tests of the repository. Eleven public functions are ported. The batch functions, the forms ending in `_ratio`, `_i64`, `_u` and `_propagate`, and several named types are not in Blood yet.

Blood is pre-alpha. It changes often and is not for production use. This package is tested with Blood 0.0.25 only. This package is young.

The licence is MIT or Apache-2.0, at your option.

To add the package, run this line, with the commit that the owner names:

blood pkg add github:ricemath/ricemath-rounding@TAG-OR-COMMIT --path blood/rounding

Then run `blood pkg lock`. To report a fault, open it in the repository at https://github.com/ricemath/ricemath-rounding.

## Proof list

Each statement and number of the texts, with the file that proves it at the repository head:

- "Round decimal numbers with a rule you choose", the list of functions and the modes: `blood/README.md` (sections Modes and readings, and Functions).
- "native Blood package", "no C code", "calls no C library and no Rust library": `blood/README.md` (the line `This package is a native port`) and `blood/rounding/package.blood`.
- "declares `caps: []`": `blood/rounding/package.blood`.
- "Eleven public functions are ported, six names with an f32 form for five of them": `blood/rounding/decimals.blood`, `blood/rounding/figures.blood`, `blood/rounding/format.blood`, `blood/rounding/multiple.blood` (the `pub fn` lines; eleven in total, with `divide_rounded` having no f32 form).
- "The batch functions, the forms ending in `_ratio`, `_i64`, `_u` and `_propagate`, and several named types are not ported": the line `Not in this language:` in `blood/README.md`.
- "tested with Blood 0.0.25", "Blood is pre-alpha", "not for production use": `blood/README.md` (the bold paragraph under the title) and the `blood --version` output in this run: `blood 0.0.25 (store vintage #e480e909)`.
- "this package is young": `blood/README.md` (section Release notes: the functions above, with tests).
- "Licence: MIT or Apache-2.0": `blood/README.md` (the footer) and the files `LICENSE-MIT` and `LICENSE-APACHE`.
- "ricemath-rounding" and the repository address `https://github.com/ricemath/ricemath-rounding`: the links in `blood/README.md`.
- "Each ported function gives the same bits as the Rust library in the tests of the repository": NOT PROVEN in this run. `blood/rounding/*_tests.blood` test fixed values, such as `round_decimals(2.675, 2, .HalfUp, .Shortest)? == 2.68`. The release note of `blood/README.md` and the section Coverage of `blood/PERFORMANCE.md` speak of an exact replay of the Rust values. No Blood test file was found that reads `tests/fixtures/values.tsv`. The owner must confirm the replay test before a post, or remove the sentence.
- The install line `blood pkg add github:ricemath/ricemath-rounding@TAG-OR-COMMIT --path blood/rounding`: the same form as the line in `blood/README.md`, where the place is `<full commit>`. The place is `TAG-OR-COMMIT` in this file because no tag exists (`git tag -l` shows only `py-v0.1.0`).
- "Blood guide packages": `blood guide packages` prints the rules of packages; it names no registry.
- "Report faults in the repository": `blood/README.md` names no issue page for this package. The link is the repository address only.
- No speed number is in the texts. `blood/PERFORMANCE.md` has only measurements with variation above 10 percent, which do not justify a speed claim.
- "the package is young" and the absence of the words `first`, `fastest` and `production-ready` in the texts: checked by reading this file in this run.
