# Methods: figures

## round_significant

**What it calculates.** The value `x` rounded to `n` significant decimal digits.

**Equation.** Let `e = floor(log10 |x|)`. The result is `round_decimals(x, n - 1 - e)`. The code finds `e` from the digit text, not with a logarithm.

**Steps in the code.**
1. Reject a value that is not finite, and `n = 0` (`InvalidInput`).
2. Write `|x|` as digits with a leading 0 (same as `round_decimals`).
3. Find the first nonzero digit. When there is none, `x` is zero: return `x`.
4. The cut is the position of that digit plus `n`. When the cut is past the buffer, return `x`.
5. The exponent is the point position minus the cut. Round and convert as in `round_decimals`.
6. A carry (9.99 to 2 figures) gives 10: the leading zero of the buffer takes it.

No iteration and no series.

**Range and errors.** `x` finite; `n >= 1`. `Overflow` when the result is not finite. Zero keeps its sign.

**Source.** No source was read. This function is in the gap list.
