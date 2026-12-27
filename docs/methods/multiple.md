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

**Derivation.** This is an independent derivation. No outside source is used or claimed. Let `D` be the digit string of `|x|` and `p` the number of digits before the point. A cut at digit position `c` splits `D` into a kept integer `K` (the first `c` digits) and a dropped fraction `F = 0.f1f2...` with `0 <= F < 1`. Then `|x| * 10^(c-p) = K + F` exactly, because a decimal digit string is a sum of digit times power of ten. The whole-number rounding of the mode is `m(K + F) = K` or `K + 1`. The mode decides from the sign, the parity of `K`, the comparison of `F` with 1/2 and whether `F = 0`. `F` is compared with 1/2 digit by digit: `f1 < 5` is less; `f1 > 5` is greater; `f1 = 5` is a tie when all later digits are zero and greater otherwise. Every step is an integer or digit step, so there is no rounding error before the last step. Adding 1 to `K` is a carry along the digits and ends because `D` has a leading 0. The last step converts the result digits to the nearest float of the type: one rounding only. Let `s > 0` be the step. `x / s = A / B` with `A` and `B` whole numbers, once `|x|` and `s` are written as digit integers times powers of ten and the powers are aligned. Long division gives `A = q * B + r` with `0 <= r < B`, so `F = r / B` and `K = q`. The test `F` against 1/2 is the test `2r` against `B`. The result is `sign(x) * s * m(q + F)`; the product is exact in big integers and has one conversion to float. The buffer of 6144 bits holds every finite pair of floats at the same power; a larger need is reported as `Overflow`.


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

**Derivation.** This is an independent derivation. No outside source is used or claimed. Let `D` be the digit string of `|x|` and `p` the number of digits before the point. A cut at digit position `c` splits `D` into a kept integer `K` (the first `c` digits) and a dropped fraction `F = 0.f1f2...` with `0 <= F < 1`. Then `|x| * 10^(c-p) = K + F` exactly, because a decimal digit string is a sum of digit times power of ten. The whole-number rounding of the mode is `m(K + F) = K` or `K + 1`. The mode decides from the sign, the parity of `K`, the comparison of `F` with 1/2 and whether `F = 0`. `F` is compared with 1/2 digit by digit: `f1 < 5` is less; `f1 > 5` is greater; `f1 = 5` is a tie when all later digits are zero and greater otherwise. Every step is an integer or digit step, so there is no rounding error before the last step. Adding 1 to `K` is a carry along the digits and ends because `D` has a leading 0. The last step converts the result digits to the nearest float of the type: one rounding only. Take `a` and `b` whole numbers with `b != 0`. Division with remainder gives `|a| = q * |b| + r`, `0 <= r < |b|`, so `q = floor(|a| / |b|)` and `F = r / |b|`. The tie test `F` against 1/2 is `2r` against `|b|`; `2r < 2|b|` fits in `u64` because `|b| <= 2^63`. The sign of the quotient is negative when the signs of `a` and `b` differ. The result `sign * (q + i)` fits `i64` except for `i64::MIN / -1`, whose value `2^63` is outside the range.

