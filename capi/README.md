# C library

The C library of `ricemath-rounding`. The header is `include/ricemath_rounding.h`. The full page is `docs/c-api.md`.

## Number types

Each function has the plain form with `double`. Some have more forms:

- `_f32` takes and gives `float`.
- `_ratio` takes `rm_ratio { int64_t num; int64_t den; }` for each real input and gives an `rm_ratio`. A result that does not fit is an error. An integer ratio that `double` cannot hold without rounding is an input error.
- `_i64` takes `int64_t` for each real input and gives an `rm_ratio`. C changes an `int64_t` to `double` with no message, also above 2^53. This form refuses 2^53 + 1 with an error. An `int32_t` goes in with no loss.

```c
float f;
rm_ratio r;
rm_rounding_round_to_multiple_f32(7.5F, 0.5F, 6, 0, &f, NULL); /* status 0, f = 7.5 */
rm_rounding_round_to_multiple_i64(7, 2, 6, 0, &r, NULL); /* status 0, r = 6/1 */
rm_rounding_round_to_multiple_ratio((rm_ratio){15, 2}, (rm_ratio){1, 2}, 6, 0, &r, NULL); /* r = 15/2 */
```

`divide_rounded` has no real number, so it has no such form. `round_decimals`, `round_significant`, `write_fixed` and `write_scientific` have `_f32` only.
`python3 -I tools/gen_capi_forms.py` writes `src/forms.rs` from `docs/number-forms.tsv`.
