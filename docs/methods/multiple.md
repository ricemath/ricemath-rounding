# Methods: multiple

## round_to_multiple

**What it calculates.** The multiple of `step` nearest to `x` by the rule of the mode.

**Equation.** The result is `step * m(x / step)`, with `m` the whole-number rounding of the mode. The quotient is a ratio of two decimal numbers and is never made with a float division.

**Steps in the code.**
1. Reject `x` not finite, and `step` not finite or not greater than zero (`InvalidInput`).
2. When `x` is zero, return `x`.
3. Take `|x|` and `step` as digit text (exact binary value, or shortest text, by the `Reading`). Turn each into a big integer and a power of ten.
4. Divide the big integers (long division in a fixed buffer of 6144 bits). Get a quotient and a remainder.
5. Compare twice the remainder with the divisor, and ask the mode (`Mode::increments`). Add 1 to the quotient when it says yes.
6. Multiply the quotient by the step digits, write the digits with the exponent, and parse as the nearest float. Give back the sign of `x`.

**Range and errors.** `InvalidInput` naming `x` or `step`. `Overflow` when the result is not finite or (a safeguard) when the buffer is too small.

**Source.** No source was read. This function is in the gap list.

## divide_rounded

**What it calculates.** The quotient `a / b` rounded to a whole number by the mode, with whole numbers only.

**Equation.** `a = q*b + r` with `q = floor(|a| / |b|)` and `0 <= r < |b|`. The result is `sign * (q + i)`, where `i` is 1 when the mode asks for it.

**Steps in the code.**
1. Reject `b = 0` (`InvalidInput`).
2. The sign is negative when `a` and `b` have different signs. Divide `|a|` by `|b|` as `u64`: quotient and remainder.
3. Compare `2r` with `|b|` (it fits in `u64`): less, equal (tie) or greater.
4. Ask the mode with the sign, the parity of `q`, the comparison and `r = 0`. Add 1 to `q` when it says yes.
5. Apply the sign in `i128` and convert to `i64`; fail with `Overflow` when it does not fit (only `i64::MIN / -1`).

**Range and errors.** `b` not zero; `Overflow` only for `i64::MIN / -1`.

**Source.** No source was read. This function is in the gap list.
