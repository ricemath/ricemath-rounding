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

**Source.** No source was read. This function is in the gap list.

## write_scientific

**What it calculates.** The text of `x` as `d.ddde<exp>`: one digit, `d` fraction digits, and a decimal exponent with no plus sign.

**Equation.** `x = c * 10^e` with `1 <= c < 10`, and `c` rounded to `d` places by the mode. When rounding gives 10, the text is `1.00...` with `e + 1`.

**Steps in the code.**
1. Prepare the digits. Find the first nonzero digit. The exponent is the point position minus that position minus 1. For zero, the exponent is 0.
2. Round at the first digit plus `d` plus 1.
3. If a digit appeared before the first digit (a carry), step back one position and add 1 to the exponent.
4. Write the sign, then the digits (or `0` and zeros for a zero, `1` and zeros for a carry), `.` when `d > 0`, and `e` with the exponent.

**Range and errors.** The same as `write_fixed`.

**Source.** No source was read. This function is in the gap list.
