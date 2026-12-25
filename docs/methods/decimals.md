# Methods: decimals

## round_decimals

**What it calculates.** The value `x` rounded to `d` places after the decimal point. A negative `d` rounds to tens, hundreds and so on.

**Equation.** With `s = 10^d`, the result is `sign(x) * m(|x| * s) / s`. Here `m` is the whole-number rounding of the chosen `Mode`. The code does not multiply: it works on decimal digits, so no float error enters.

**Steps in the code.**
1. Reject a value that is not finite, and a `d` outside -1100..=1100 (`InvalidInput`).
2. Write `|x|` as ASCII digits with one leading 0 for a carry. `Reading::Exact` writes the full binary value with 1074 fraction digits. `Reading::Shortest` writes the shortest text that gives the same float.
3. Find the cut: the point position plus `d` (for a negative `d`, the point position minus `-d`).
4. If the cut is past the last digit, return `x` unchanged. If the cut is before the first digit, no digit is kept and the dropped part is the whole number.
5. Compare the dropped digits with one half: less, equal (a tie) or greater. Find if they are all zero.
6. Ask the mode (`Mode::increments`) with the sign, the parity of the last kept digit, the comparison and the zero flag. When it says yes, add 1 to the kept digits with a carry.
7. Write the kept digits with the exponent `-d`, parse them as a float of the type (nearest float), and give back the sign of `x`.

There is no iteration and no series. The loops run over the digit buffer once.

**Range and errors.** `x` finite, `-1100 <= d <= 1100` (`InvalidInput` naming `x` or `decimals`). `Overflow` when the digits do not fit the buffer or the result is not finite. A result that rounds to zero keeps the sign of `x`.

**Source.** No source was read. The rule is the usual rounding of a decimal number to a place. This function is in the gap list.
