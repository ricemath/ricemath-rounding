# PLAN: ricemath-rounding

Status: seeded. The seed holds the error type, `round_decimals`, types `Mode` and `Reading`, the fixtures of every planned function and
the gate. The other functions come row by row. The root crate is public with version 0.1.0.

Decimal rounding of f32 and f64 with a stated rule: decimal places, significant figures, multiples and integer division, with seven modes that include banker's rounding, on the exact binary value or on the shortest decimal text. no_std, no allocation.

## Functions

- `mode`: Mode, Reading (seed)
- `decimals`: round_decimals(x, decimals, mode, reading) (seed)
- `figures`: round_significant(x, figures: u32, mode, reading)
- `multiple`: round_to_multiple(x, step, mode, reading), divide_rounded(a: i64, b: i64, mode) -> i64
- `format`: write_fixed(x, decimals: u32, mode, reading, out), write_scientific(x, decimals: u32, mode, reading, out) (the exact decimal text, never a second rounding)

Signatures are the short form: a function that can fail gives `Result<_, Error>`, `out` and `work` or
`scratch` are slices of the caller, and a float function is generic over the sealed trait `Float`.

## Limits of the scope

No decimal number type, no money type, no locale text and no random rounding.

## Design

- `no_std` with no allocation: the caller gives each buffer. No `unsafe`. Dependency: none.
- An error names the argument and the rule. A function that returns an error leaves `out` unchanged where
  that costs nothing, and its doc comment says so.
- No function panics for any input. Integer results that do not fit give `Error::Overflow`.

## Fixtures

`tests/fixtures/values.tsv` has the columns function, args, error, value, scale. Arguments have a semicolon
between them, list items a comma, and lists of lists a vertical bar. The generator uses the Python modules `decimal` and `fractions` on the exact value of each float.

## Rows

1. `ROUNDING-SIGNIFICANT-FIGURES`: round to a number of significant figures
2. `ROUNDING-MULTIPLES-AND-INTEGER-DIVISION`: round to a multiple of a step, and integer division with a rounding mode
3. `ROUNDING-FORMAT`: write a float as fixed or scientific decimal text with a rounding mode
4. The C library in `capi/`, then the wasm package in `wasm/`, then the Python package in `python/`.
