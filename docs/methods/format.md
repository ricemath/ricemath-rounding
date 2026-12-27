# Methods: format

Both functions share one preparation step (`prepare`): reject a value that is not finite or `decimals > 1100` (`InvalidInput`), then write `|x|` as digits with one leading 0.

## write_fixed

**What it calculates.** The text of `x` rounded to `d` places, with exactly `d` digits after the point and no point when `d = 0`.

**Equation.** The text is the decimal digits of `sign(x) * m(|x| * 10^d) / 10^d`, with `m` the whole-number rounding of the mode.

**Steps in the code.**
1. Prepare the digits.
2. The cut is the point position plus `d`. Round the prefix once with the mode (`round_at`).
3. Write `-` when `x` is negative, also when the result is `-0.00`.
4. Skip the leading zeros of the integer part, but keep one digit.
5. Write the integer digits. When `d > 0`, write `.` and the `d` fraction digits, padding with zeros after the last digit.

**Range and errors.** `InvalidInput` (`x`, `decimals`), `Overflow` when the digits do not fit the buffer, `Write` when the writer fails. In the last case part of the text can be written.

**Derivation.** This is an independent derivation. No outside source is used or claimed. Let `D` be the digit string of `|x|` and `p` the number of digits before the point. A cut at digit position `c` splits `D` into a kept integer `K` (the first `c` digits) and a dropped fraction `F = 0.f1f2...` with `0 <= F < 1`. Then `|x| * 10^(c-p) = K + F` exactly, because a decimal digit string is a sum of digit times power of ten. The whole-number rounding of the mode is `m(K + F) = K` or `K + 1`. The mode decides from the sign, the parity of `K`, the comparison of `F` with 1/2 and whether `F = 0`. `F` is compared with 1/2 digit by digit: `f1 < 5` is less; `f1 > 5` is greater; `f1 = 5` is a tie when all later digits are zero and greater otherwise. Every step is an integer or digit step, so there is no rounding error before the last step. Adding 1 to `K` is a carry along the digits and ends because `D` has a leading 0. The last step converts the result digits to the nearest float of the type: one rounding only. Take `c = p + d`. The text of `m(|x| * 10^d) / 10^d` is the digits of `K` or `K + 1`, with the point placed `d` digits from the right. Dividing by `10^d` only moves the point, so no arithmetic is lost. Padding with zeros adds no value. The sign `-` is written for a negative `x` even when the result is zero.


## write_scientific

**What it calculates.** The text of `x` as `d.ddde<exp>`: one digit, `d` fraction digits, and a decimal exponent with no plus sign.

**Equation.** `x = c * 10^e` with `1 <= c < 10`, and `c` rounded to `d` places by the mode. When rounding gives 10, the text is `1.00...` with `e + 1`.

**Steps in the code.**
1. Prepare the digits. Find the first nonzero digit. The exponent is the point position minus that position minus 1. For zero, the exponent is 0.
2. Round at the first digit plus `d` plus 1.
3. If a digit appeared before the first digit (a carry), step back one position and add 1 to the exponent.
4. Write the sign, then the digits (or `0` and zeros for a zero, `1` and zeros for a carry), `.` when `d > 0`, and `e` with the exponent.

**Range and errors.** The same as `write_fixed`.

**Derivation.** This is an independent derivation. No outside source is used or claimed. Let `D` be the digit string of `|x|` and `p` the number of digits before the point. A cut at digit position `c` splits `D` into a kept integer `K` (the first `c` digits) and a dropped fraction `F = 0.f1f2...` with `0 <= F < 1`. Then `|x| * 10^(c-p) = K + F` exactly, because a decimal digit string is a sum of digit times power of ten. The whole-number rounding of the mode is `m(K + F) = K` or `K + 1`. The mode decides from the sign, the parity of `K`, the comparison of `F` with 1/2 and whether `F = 0`. `F` is compared with 1/2 digit by digit: `f1 < 5` is less; `f1 > 5` is greater; `f1 = 5` is a tie when all later digits are zero and greater otherwise. Every step is an integer or digit step, so there is no rounding error before the last step. Adding 1 to `K` is a carry along the digits and ends because `D` has a leading 0. The last step converts the result digits to the nearest float of the type: one rounding only. Write `|x| = c * 10^e` with `1 <= c < 10`. The first nonzero digit is at position `s`, so `e = p - s - 1`. Rounding `c` to `d` places is a cut at `s + d + 1`. If `K + 1` carries into a new leading digit, then `c` rounded to 10, and `10 * 10^e = 1 * 10^(e+1)`, so the text is `1.00...` with `e + 1`. For `x = 0` the exponent is 0 by definition of the format.

