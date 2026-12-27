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

**Derivation.** This is an independent derivation. No outside source is used or claimed. Let `D` be the digit string of `|x|` and `p` the number of digits before the point. A cut at digit position `c` splits `D` into a kept integer `K` (the first `c` digits) and a dropped fraction `F = 0.f1f2...` with `0 <= F < 1`. Then `|x| * 10^(c-p) = K + F` exactly, because a decimal digit string is a sum of digit times power of ten. The whole-number rounding of the mode is `m(K + F) = K` or `K + 1`. The mode decides from the sign, the parity of `K`, the comparison of `F` with 1/2 and whether `F = 0`. `F` is compared with 1/2 digit by digit: `f1 < 5` is less; `f1 > 5` is greater; `f1 = 5` is a tie when all later digits are zero and greater otherwise. Every step is an integer or digit step, so there is no rounding error before the last step. Adding 1 to `K` is a carry along the digits and ends because `D` has a leading 0. The last step converts the result digits to the nearest float of the type: one rounding only. Let `e = floor(log10 |x|)`. The first nonzero digit of `D` is at position `p - e - 1` (counting from 0), because `10^e <= |x| < 10^(e+1)`. Keeping `n` significant digits is rounding at `d = n - 1 - e` places, so the cut is `c = (p - e - 1) + n`. The derivation of `round_decimals` then gives the result. A carry such as 9.99 to two figures gives `10`, which the leading zero of `D` holds.

