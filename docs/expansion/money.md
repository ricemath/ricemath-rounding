# Money arithmetic: function list

This is a design list. It adds no money module or executable API.
All formulas below are derived here from integer arithmetic and conservation of value.
No currency table, legal tax rule, market rate or fitted constant is assumed.

## Conventions

Amounts use whole minor units of one currency. An amount has signed 64-bit range
-9223372036854775808 through 9223372036854775807. Let M = 9223372036854775807.
A nonnegative amount has range 0..=M. A count or weight is an integer in 0..=M.
Each list is finite. A nonempty list has length 1..=M. Indexes start at zero.
All arithmetic in the formulas is exact before the stated rounding.
An integer result outside the signed 64-bit range is an Overflow error.
This rule includes each member of a returned list. Inputs outside a stated range
are InvalidInput errors. No intermediate rounding is implied.
An exact ratio is reduced; a numerator or denominator outside signed 64-bit range
is an Overflow error. Its denominator must be positive.
A ratio input is a signed 64-bit numerator and a denominator in 1..=M.
Lengths, output buffers and arithmetic errors must be specified by each code task.
There is no allocation requirement here that overrides the library rule: callers
provide any output and work buffers. A short buffer must return an error.

R(x, mode) rounds an exact rational x to an integer. It uses the existing Mode:
HalfEven, HalfUp, HalfDown, Up, Down, Ceiling or Floor.
Examples that use R explicitly supply mode=HalfEven, abbreviated H.
H chooses the nearest integer; an exact tie chooses the even integer.
The exponent d is a caller value, not a currency lookup. Set S(d) = 10^d.
The range 0..=18 ensures S(d) fits a signed 64-bit integer.
For percentage p, the number 100 defines one hundred parts; it is not measured data.
List sums and products use their mathematical values, even if an intermediate
would exceed a machine word. Implementations must use checked exact arithmetic.

Each worked result was first obtained by hand from the formula. Each Check
then recomputes it with exact Python fractions or a separate integer identity.
F(a,b) means the exact fraction a/b. Python round on a fraction is H.
Checks use Python list syntax, sum, abs, min, max, sorted and integer arithmetic.
These are worked design examples, not fixture values. No fixture file is changed.

## Already here

The public API in src/lib.rs and the function page docs/pages/functions.md has:

- round_decimals: decimal-place rounding.
- round_significant: significant-figure rounding.
- round_to_multiple: floating-point increment rounding.
- divide_rounded: signed integer division with a Mode.
- write_fixed: rounded fixed decimal text.
- write_scientific: rounded scientific text.
- round_to_multiple_ratio: exact-number increment rounding, generated from the multiple module.

The new functions below use integer money contracts. They can reuse divide_rounded
and Mode internally. They do not re-list a current public function.
The lists use 60 functions in five parts. Subject counts are 8 minor-unit functions,
8 cash functions, 12 allocation functions, 8 bill functions, 12 percentage functions,
7 conversion functions and 5 checks. Related subjects share a part to keep 10 to 14
functions in each part.

## Part 1: Minor units and amount checks

### minor_unit_scale

Input: d | unit: decimal places | range: integer 0..=18
Result: minor units per major unit; integer
Formula: S(d) = 10^d.
Errors: Invalid d.
Derivation: A decimal place multiplies the number of subdivisions by ten.

- d=0 -> 1. Check: `F(1,1)` = 1.
- d=2 -> 100. Check: `F(1000,10)` = 100.
- d=3 -> 1000. Check: `F(1000000,1000)` = 1000.

### major_to_minor_exact

Input: major | unit: major units | range: exact ratio in [-M,M]
Input: d | unit: decimal places | range: integer 0..=18
Result: minor units; integer
Formula: result = major * S(d), only if integral.
Errors: Invalid input; nonintegral result; Overflow.
Derivation: Each major unit contains S(d) minor units.

- major=123/100, d=2 -> 123. Check: `F(123,100)*100` = 123.
- major=-3/2, d=2 -> -150. Check: `F(-3,2)*100` = -150.
- major=7, d=0 -> 7. Check: `F(7,1)` = 7.

### minor_to_major_ratio

Input: amount | unit: minor units | range: signed 64-bit integer
Input: d | unit: decimal places | range: integer 0..=18
Result: major units; exact ratio
Formula: result = amount / S(d).
Errors: Invalid d; ratio Overflow.
Derivation: Divide the integer count by the count in one major unit.

- amount=123, d=2 -> 123/100. Check: `F(1,1)+F(23,100)` = 123/100.
- amount=-150, d=2 -> -3/2. Check: `F(-1,1)-F(50,100)` = -3/2.
- amount=7, d=0 -> 7. Check: `F(14,2)` = 7.

### rescale_minor_exact

Input: amount | unit: minor units | range: signed 64-bit integer
Input: old_d | unit: decimal places | range: integer 0..=18
Input: new_d | unit: decimal places | range: integer 0..=18
Result: new minor units; integer
Formula: result = amount * S(new_d) / S(old_d), only if integral.
Errors: Invalid exponent; nonintegral result; Overflow.
Derivation: Equate the major-unit values before and after the change.

- amount=123, old_d=2, new_d=3 -> 1230. Check: `F(123,100)*1000` = 1230.
- amount=120, old_d=2, new_d=1 -> 12. Check: `F(120,100)*10` = 12.
- amount=-7, old_d=0, new_d=2 -> -700. Check: `F(-7,1)*100` = -700.

### rescale_minor_rounded

Input: amount | unit: minor units | range: signed 64-bit integer
Input: old_d | unit: decimal places | range: integer 0..=18
Input: new_d | unit: decimal places | range: integer 0..=18
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: new minor units; integer
Formula: result = R(amount * S(new_d) / S(old_d), mode).
Errors: Invalid input; Overflow.
Derivation: Rescale the exact major-unit value, then round once.

- amount=125, old_d=2, new_d=1, mode=H -> 12. Check: `round(F(125,100)*10)` = 12.
- amount=135, old_d=2, new_d=1, mode=H -> 14. Check: `round(F(135,100)*10)` = 14.
- amount=-125, old_d=2, new_d=1, mode=H -> -12. Check: `round(F(-125,100)*10)` = -12.

### split_major_minor

Input: amount | unit: minor units | range: signed 64-bit integer
Input: d | unit: decimal places | range: integer 0..=18
Result: (sign, whole major units, residual minor units); integers
Formula: sign is -1, 0 or 1; whole=floor(abs(amount)/S(d)); residual=abs(amount)-whole*S(d).
Errors: Invalid d; Overflow if whole cannot fit.
Derivation: The quotient and remainder reconstruct the magnitude without a negative residual.

- amount=123, d=2 -> (1, 1, 23). Check: `(1, (123-23)//100, 123-100)` = (1, 1, 23).
- amount=-205, d=2 -> (-1, 2, 5). Check: `(-1, (205-5)//100, 205-200)` = (-1, 2, 5).
- amount=0, d=3 -> (0, 0, 0). Check: `(0,0//1000,0-0*1000)` = (0, 0, 0).

### join_major_minor

Input: sign | unit: sign | range: integer -1, 0 or 1; zero iff both components are zero
Input: whole | unit: major units | range: integer 0..=M
Input: residual | unit: minor units | range: integer 0..S(d)-1
Input: d | unit: decimal places | range: integer 0..=18
Result: minor units; integer
Formula: result = sign * (whole*S(d)+residual).
Errors: Invalid exponent, sign or residual; Overflow.
Derivation: This is the inverse of split_major_minor on its valid range.

- sign=1, whole=1, residual=23, d=2 -> 123. Check: `F(123,100)*100` = 123.
- sign=-1, whole=2, residual=5, d=2 -> -205. Check: `F(-205,100)*100` = -205.
- sign=0, whole=0, residual=0, d=3 -> 0. Check: `F(0,1000)*1000` = 0.

### minor_unit_remainder

Input: amount | unit: minor units | range: signed 64-bit integer
Input: d | unit: decimal places | range: integer 0..=18
Result: minor units; nonnegative integer
Formula: result = abs(amount) modulo S(d).
Errors: Invalid d.
Derivation: Remove all whole major units from the magnitude.

- amount=123, d=2 -> 23. Check: `123-1*100` = 23.
- amount=-205, d=2 -> 5. Check: `205-2*100` = 5.
- amount=999, d=0 -> 0. Check: `999-999*1` = 0.

### amount_in_range

Input: amount | unit: minor units | range: signed 64-bit integer
Input: lower, upper | unit: minor units each | range: signed 64-bit integers; lower <= upper
Result: boolean
Formula: result = lower <= amount and amount <= upper.
Errors: Reversed bounds.
Derivation: Membership in a closed interval is the conjunction of its two inequalities.

- amount=5, lower=0, upper=10 -> true. Check: `abs(F(5)-5)<=5` = true.
- amount=-1, lower=0, upper=10 -> false. Check: `abs(F(-1)-5)<=5` = false.
- amount=10, lower=0, upper=10 -> true. Check: `abs(F(10)-5)<=5` = true.

### amount_is_nonnegative

Input: amount | unit: minor units | range: signed 64-bit integer
Result: boolean
Formula: result = amount >= 0.
Errors: None for a valid signed integer.
Derivation: A debit sign test includes zero.

- amount=0 -> true. Check: `F(0).numerator>=0` = true.
- amount=-1 -> false. Check: `F(-1).numerator>=0` = false.
- amount=7 -> true. Check: `F(14,2).numerator>=0` = true.

### amount_is_multiple

Input: amount | unit: minor units | range: signed 64-bit integer
Input: increment | unit: minor units | range: integer 1..=M
Result: boolean
Formula: result = amount modulo increment == 0.
Errors: Invalid increment.
Derivation: An exact integer quotient means no partial increment remains.

- amount=125, increment=5 -> true. Check: `F(125,5).denominator==1` = true.
- amount=123, increment=5 -> false. Check: `F(123,5).denominator==1` = false.
- amount=-10, increment=5 -> true. Check: `F(-10,5).denominator==1` = true.

### amount_sum_matches

Input: amounts | unit: minor units per entry | range: list length 0..=M; each signed 64-bit integer
Input: expected | unit: minor units | range: signed 64-bit integer
Result: boolean
Formula: result = exact sum(amounts) == expected.
Errors: None for valid inputs; compare without truncating an overflowing sum.
Derivation: Equality can be tested by an exact zero residual.

- amounts=[40,60], expected=100 -> true. Check: `F(40)+F(60)-100==0` = true.
- amounts=[40,60], expected=99 -> false. Check: `F(40)+F(60)-99==0` = false.
- amounts=[], expected=0 -> true. Check: `F(0)==0` = true.

### amount_within_tolerance

Input: amount | unit: minor units | range: signed 64-bit integer
Input: reference | unit: minor units | range: signed 64-bit integer
Input: tolerance | unit: minor units | range: integer 0..=M
Result: boolean
Formula: result = abs(amount-reference) <= tolerance.
Errors: Invalid tolerance; compute the difference exactly.
Derivation: The closed interval about the reference has radius tolerance.

- amount=102, reference=100, tolerance=2 -> true. Check: `F(102) >= 98 and F(102)<=102` = true.
- amount=103, reference=100, tolerance=2 -> false. Check: `F(103)>=98 and F(103)<=102` = false.
- amount=-1, reference=0, tolerance=1 -> true. Check: `-1<=F(-1)<=1` = true.

## Part 2: Cash rounding and direct conversion

### cash_round_amount

Input: amount | unit: minor units | range: signed 64-bit integer
Input: increment | unit: minor units | range: integer 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: minor units; integer multiple of increment
Formula: result = increment * R(amount/increment, mode).
Errors: Invalid increment or mode; Overflow.
Derivation: Round the exact number of cash increments, then restore the unit.

- amount=123, increment=5, mode=H -> 125. Check: `5*round(F(123,5))` = 125.
- amount=122, increment=5, mode=H -> 120. Check: `5*round(F(122,5))` = 120.
- amount=-125, increment=10, mode=H -> -120. Check: `10*round(F(-125,10))` = -120.

### cash_round_adjustment

Input: amount | unit: minor units | range: signed 64-bit integer
Input: increment | unit: minor units | range: integer 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: minor units; signed integer
Formula: result = cash_round_amount(amount,increment,mode)-amount.
Errors: Invalid input; rounded amount or adjustment Overflow.
Derivation: The adjustment is the difference between payable cash and the unrounded amount.

- amount=123, increment=5, mode=H -> 2. Check: `5*round(F(123,5))-123` = 2.
- amount=122, increment=5, mode=H -> -2. Check: `5*round(F(122,5))-122` = -2.
- amount=-125, increment=10, mode=H -> 5. Check: `10*round(F(-125,10))+125` = 5.

### cash_round_total

Input: amounts | unit: minor units per entry | range: list length 0..=M; each signed 64-bit integer
Input: increment | unit: minor units | range: integer 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: minor units; integer
Formula: result = cash_round_amount(sum(amounts),increment,mode).
Errors: Invalid input; exact total or result Overflow.
Derivation: Combine a transaction before applying its one cash rounding.

- amounts=[12,12], increment=5, mode=H -> 25. Check: `5*round((F(12)+12)/5)` = 25.
- amounts=[13,13], increment=5, mode=H -> 25. Check: `5*round((F(13)+13)/5)` = 25.
- amounts=[], increment=5, mode=H -> 0. Check: `5*round(F(0,5))` = 0.

### cash_round_lines

Input: amounts | unit: minor units per entry | range: list length 0..=M; each signed 64-bit integer
Input: increment | unit: minor units | range: integer 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: minor units per line; integer list
Formula: result[i] = cash_round_amount(amounts[i],increment,mode).
Errors: Invalid input; any line result Overflow; short output buffer.
Derivation: Each line is a separate cash settlement. This differs from rounding a total.

- amounts=[12,12], increment=5, mode=H -> [10, 10]. Check: `[5*round(F(12,5)),5*round(F(12,5))]` = [10, 10].
- amounts=[13,13], increment=5, mode=H -> [15, 15]. Check: `[5*round(F(13,5)),5*round(F(13,5))]` = [15, 15].
- amounts=[-12,0], increment=5, mode=H -> [-10, 0]. Check: `[5*round(F(-12,5)),5*round(F(0,5))]` = [-10, 0].

### cash_due

Input: amount | unit: minor units | range: integer 0..=M
Input: paid | unit: minor units | range: integer 0..=M
Input: increment | unit: minor units | range: integer 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: minor units still owed; nonnegative integer
Formula: result = max(cash_round_amount(amount,increment,mode)-paid,0).
Errors: Invalid input; rounded amount Overflow.
Derivation: Subtract earlier payments from the cash settlement, and clamp an overpayment to zero.

- amount=123, paid=100, increment=5, mode=H -> 25. Check: `max(5*round(F(123,5))-100,0)` = 25.
- amount=123, paid=125, increment=5, mode=H -> 0. Check: `max(5*round(F(123,5))-125,0)` = 0.
- amount=122, paid=0, increment=5, mode=H -> 120. Check: `max(5*round(F(122,5)),0)` = 120.

### cash_change

Input: amount | unit: minor units | range: integer 0..=M
Input: tender | unit: minor units | range: integer 0..=M
Input: increment | unit: minor units | range: integer 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: change in minor units; nonnegative integer
Formula: rounded=cash_round_amount(amount,increment,mode); result=tender-rounded.
Errors: Invalid input; insufficient tender; rounded amount Overflow.
Derivation: Conservation of the payment requires rounded + change = tender.

- amount=123, tender=200, increment=5, mode=H -> 75. Check: `200-5*round(F(123,5))` = 75.
- amount=122, tender=120, increment=5, mode=H -> 0. Check: `120-5*round(F(122,5))` = 0.
- amount=0, tender=50, increment=5, mode=H -> 50. Check: `50-5*round(F(0,5))` = 50.

### cash_tender_sufficient

Input: amount | unit: minor units | range: integer 0..=M
Input: tender | unit: minor units | range: integer 0..=M
Input: increment | unit: minor units | range: integer 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: boolean
Formula: result = tender >= cash_round_amount(amount,increment,mode).
Errors: Invalid input; rounded amount Overflow.
Derivation: A settlement is funded when its payment residual is nonnegative.

- amount=123, tender=124, increment=5, mode=H -> false. Check: `F(124)-5*round(F(123,5))>=0` = false.
- amount=123, tender=125, increment=5, mode=H -> true. Check: `F(125)-5*round(F(123,5))>=0` = true.
- amount=122, tender=120, increment=5, mode=H -> true. Check: `F(120)-5*round(F(122,5))>=0` = true.

### cash_increment_remainder

Input: amount | unit: minor units | range: signed 64-bit integer
Input: increment | unit: minor units | range: integer 1..=M
Result: minor units; nonnegative integer smaller than increment
Formula: result = amount - floor(amount/increment)*increment.
Errors: Invalid increment.
Derivation: Euclidean division gives a nonnegative residual, including for a negative amount.

- amount=123, increment=5 -> 3. Check: `123-24*5` = 3.
- amount=-123, increment=5 -> 2. Check: `-123-(-25)*5` = 2.
- amount=125, increment=5 -> 0. Check: `125-25*5` = 0.

### convert_amount

Input: amount | unit: minor units | range: signed 64-bit integer
Input: rate | unit: target minor units per source minor unit | range: exact ratio greater than 0; numerator and denominator 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: target minor units; integer
Formula: result = R(amount*rate,mode).
Errors: Invalid rate or mode; Overflow.
Derivation: A caller-supplied unit ratio cancels the source minor unit.

- amount=100, rate=3/2, mode=H -> 150. Check: `round(F(100)*F(3,2))` = 150.
- amount=1, rate=1/2, mode=H -> 0. Check: `round(F(1,2))` = 0.
- amount=-3, rate=1/2, mode=H -> -2. Check: `round(F(-3,2))` = -2.

### inverse_conversion_amount

Input: target | unit: target minor units | range: signed 64-bit integer
Input: rate | unit: target minor units per source minor unit | range: exact ratio greater than 0; numerator and denominator 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: source minor units; integer
Formula: result = R(target/rate,mode).
Errors: Invalid rate or mode; Overflow.
Derivation: Invert the caller rate before rounding. This does not undo an earlier rounded conversion.

- target=150, rate=3/2, mode=H -> 100. Check: `round(F(150)*F(2,3))` = 100.
- target=1, rate=2, mode=H -> 0. Check: `round(F(1,2))` = 0.
- target=-3, rate=2, mode=H -> -2. Check: `round(F(-3,2))` = -2.

## Part 3: Conversion reconciliation, bills and tips

### conversion_remainder

Input: amount | unit: minor units | range: signed 64-bit integer
Input: rate | unit: target minor units per source minor unit | range: exact ratio greater than 0; numerator and denominator 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: target minor units; exact signed ratio
Formula: result = amount*rate - convert_amount(amount,rate,mode).
Errors: Invalid input; converted amount or ratio Overflow.
Derivation: Keep the exact residual to audit the rounded conversion.

- amount=1, rate=1/2, mode=H -> 1/2. Check: `F(1,2)-0` = 1/2.
- amount=3, rate=1/2, mode=H -> -1/2. Check: `F(3,2)-2` = -1/2.
- amount=-3, rate=1/2, mode=H -> 1/2. Check: `F(-3,2)+2` = 1/2.

### convert_total

Input: amounts | unit: minor units per entry | range: list length 0..=M; each signed 64-bit integer
Input: rate | unit: target minor units per source minor unit | range: exact ratio greater than 0; numerator and denominator 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: target minor units; integer
Formula: result = R(sum(amounts)*rate,mode).
Errors: Invalid input; source total or result Overflow.
Derivation: A combined source settlement has one final rounding.

- amounts=[1,1], rate=1/2, mode=H -> 1. Check: `round((F(1)+1)/2)` = 1.
- amounts=[3,3], rate=1/2, mode=H -> 3. Check: `round((F(3)+3)/2)` = 3.
- amounts=[], rate=3/2, mode=H -> 0. Check: `round(F(0)*F(3,2))` = 0.

### convert_lines

Input: amounts | unit: minor units per entry | range: list length 0..=M; each signed 64-bit integer
Input: rate | unit: target minor units per source minor unit | range: exact ratio greater than 0; numerator and denominator 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: target minor units per line; integer list
Formula: result[i] = R(amounts[i]*rate,mode).
Errors: Invalid input; any result Overflow; short output buffer.
Derivation: Separate settlements each round once.

- amounts=[1,1], rate=1/2, mode=H -> [0, 0]. Check: `[round(F(1,2)),round(F(1,2))]` = [0, 0].
- amounts=[3,3], rate=1/2, mode=H -> [2, 2]. Check: `[round(F(3,2)),round(F(3,2))]` = [2, 2].
- amounts=[-3,0], rate=1/2, mode=H -> [-2, 0]. Check: `[round(F(-3,2)),round(F(0))]` = [-2, 0].

### conversion_rounding_difference

Input: amounts | unit: minor units per entry | range: list length 0..=M; each signed 64-bit integer
Input: rate | unit: target minor units per source minor unit | range: exact ratio greater than 0; numerator and denominator 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: target minor units; signed integer
Formula: result = sum(convert_lines(amounts,rate,mode))-convert_total(amounts,rate,mode).
Errors: Invalid input; line, total or difference Overflow.
Derivation: Subtract a single-settlement total from the sum of separate settlements.

- amounts=[1,1], rate=1/2, mode=H -> -1. Check: `round(F(1,2))+round(F(1,2))-round(F(2,2))` = -1.
- amounts=[3,3], rate=1/2, mode=H -> 1. Check: `round(F(3,2))+round(F(3,2))-round(F(6,2))` = 1.
- amounts=[2,2], rate=1/2, mode=H -> 0. Check: `round(F(2,2))+round(F(2,2))-round(F(4,2))` = 0.

### cross_conversion_amount

Input: amount | unit: minor units | range: signed 64-bit integer
Input: first_rate | unit: intermediate minor units per source minor unit | range: positive exact ratio; numerator and denominator 1..=M
Input: second_rate | unit: target minor units per intermediate minor unit | range: positive exact ratio; numerator and denominator 1..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: target minor units; integer
Formula: result = R(amount*first_rate*second_rate,mode).
Errors: Invalid rates or mode; result Overflow.
Derivation: The intermediate unit cancels. There is no rounded intermediate amount.

- amount=100, first_rate=3/2, second_rate=2/3, mode=H -> 100. Check: `round(F(100)*F(3,2)*F(2,3))` = 100.
- amount=1, first_rate=1/2, second_rate=2, mode=H -> 1. Check: `round(F(1,2)*2)` = 1.
- amount=-3, first_rate=1/2, second_rate=1/2, mode=H -> -1. Check: `round(F(-3,4))` = -1.

### bill_subtotal

Input: prices | unit: minor units per item | range: list length 0..=M; each integer 0..=M
Input: quantities | unit: item counts | range: same length as prices; each integer 0..=M
Result: minor units; nonnegative integer
Formula: result = sum(prices[i]*quantities[i]).
Errors: Invalid input; unequal lengths; Overflow.
Derivation: Extend each unit price by its count, then sum the line values.

- prices=[100,50], quantities=[2,3] -> 350. Check: `F(100)*2+F(50)*3` = 350.
- prices=[75], quantities=[4] -> 300. Check: `F(3,4)*400` = 300.
- prices=[], quantities=[] -> 0. Check: `sum([])` = 0.

### bill_tip

Input: amount | unit: minor units | range: integer 0..=M
Input: p | unit: percent of the stated tip base | range: exact ratio 0..=100
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: tip in minor units; nonnegative integer
Formula: result = R(amount*p/100,mode).
Errors: Invalid input; Overflow.
Derivation: The caller supplies the tip base. Multiply it by p hundredths; no tax policy is implied.

- amount=1000, p=15, mode=H -> 150. Check: `round(F(1000)*F(15,100))` = 150.
- amount=5, p=10, mode=H -> 0. Check: `round(F(5,10))` = 0.
- amount=15, p=10, mode=H -> 2. Check: `round(F(15,10))` = 2.

### bill_total

Input: subtotal, tax, tip, service_charge | unit: minor units each | range: each integer 0..=M
Input: discount | unit: minor units | range: integer 0..=subtotal
Result: minor units; nonnegative integer
Formula: result = subtotal-discount+tax+tip+service_charge.
Errors: Invalid input; Overflow.
Derivation: The caller supplies computed charges; addition conserves the invoice components.

- subtotal=1000, tax=80, tip=150, service_charge=0, discount=100 -> 1130. Check: `F(900)+80+150` = 1130.
- subtotal=0, tax=0, tip=0, service_charge=0, discount=0 -> 0. Check: `F(0)` = 0.
- subtotal=500, tax=30, tip=70, service_charge=20, discount=50 -> 570. Check: `F(450)+30+70+20` = 570.

### bill_split_with_tip

Input: amount | unit: minor units | range: integer 0..=M
Input: tip | unit: minor units | range: integer 0..=M
Input: people | unit: persons | range: integer 1..=M
Result: minor units per person; integer list
Formula: total=amount+tip; result=allocate_equal(total,people).
Errors: Invalid people count; total Overflow; short output buffer.
Derivation: Combine the bill and its stated tip, then distribute all residual minor units.

- amount=100, tip=20, people=3 -> [40, 40, 40]. Check: `[120//3,120//3,120//3]` = [40, 40, 40].
- amount=100, tip=1, people=3 -> [34, 34, 33]. Check: `[33+1,33+1,33]` = [34, 34, 33].
- amount=0, tip=0, people=2 -> [0, 0]. Check: `[0//2,0//2]` = [0, 0].

### bill_split_by_items

Input: charges | unit: minor units per person | range: nonempty list; each integer 0..=M; sum <= M
Input: shared | unit: minor units | range: integer 0..=M
Result: minor units per person; integer list
Formula: extras=allocate_weighted(shared,charges); result[i]=charges[i]+extras[i]. If all charges are zero, use allocate_equal(shared,length(charges)).
Errors: Invalid input; combined total Overflow; short output buffer.
Derivation: Each person pays their items and a conserved proportional share of the shared charge.

- charges=[100,200], shared=30 -> [110, 220]. Check: `[100+round(F(30,3)),200+round(F(60,3))]` = [110, 220].
- charges=[1,1], shared=1 -> [2, 1]. Check: `[1+1,1+0]` = [2, 1].
- charges=[0,0], shared=3 -> [2, 1]. Check: `[3//2+1,3//2]` = [2, 1].

### bill_balance

Input: amount | unit: minor units | range: integer 0..=M
Input: payments | unit: minor units per payment | range: list length 0..=M; each integer 0..=M
Result: minor units; signed integer, positive means owed
Formula: result = amount-sum(payments).
Errors: Invalid input; result Overflow.
Derivation: The invoice is reconciled by subtracting all payments, without cash rounding.

- amount=100, payments=[40,30] -> 30. Check: `F(100)-40-30` = 30.
- amount=100, payments=[120] -> -20. Check: `F(100)-120` = -20.
- amount=0, payments=[] -> 0. Check: `F(0)-sum([])` = 0.

### bill_change_due

Input: amount | unit: minor units | range: integer 0..=M
Input: tender | unit: minor units | range: integer 0..=M
Result: minor units of change; nonnegative integer
Formula: result = tender-amount.
Errors: Invalid input; tender < amount.
Derivation: Exact noncash settlement requires amount + change = tender.

- amount=123, tender=200 -> 77. Check: `F(200)-123` = 77.
- amount=123, tender=123 -> 0. Check: `F(123)-123` = 0.
- amount=0, tender=50 -> 50. Check: `F(50)-0` = 50.

### bill_tip_from_total

Input: total, subtotal, tax, service_charge | unit: minor units each | range: each integer 0..=M
Result: implied tip in minor units; nonnegative integer
Formula: result = total-subtotal-tax-service_charge.
Errors: Invalid input; negative result.
Derivation: Rearrange the invoice total after all other charges are known; subtotal is net of discounts.

- total=1230, subtotal=1000, tax=80, service_charge=0 -> 150. Check: `F(1230)-1080` = 150.
- total=570, subtotal=450, tax=30, service_charge=20 -> 70. Check: `F(570)-500` = 70.
- total=0, subtotal=0, tax=0, service_charge=0 -> 0. Check: `F(0)-0` = 0.

## Part 4: Allocation with no lost minor unit

All allocation outputs sum exactly to the input total. Original index breaks a tie.
Weights are dimensionless. A zero weight is permitted when the sum is positive.
Largest remainder means: form exact quotas, take each floor, then add one to
the entries with the greatest fractional remainders until the total is restored.
An exact tie goes to the lower original index. This is an explicit local rule.

### allocate_equal

Input: amount | unit: minor units | range: integer 0..=M
Input: count | unit: recipients | range: integer 1..=M
Result: minor units per recipient; nonnegative integer list
Formula: q=floor(amount/count); r=amount-q*count; first r entries get q+1, others q.
Errors: Invalid count; short output buffer.
Derivation: Division gives amount=count*q+r with 0<=r<count, so all units are used.

- amount=10, count=3 -> [4, 3, 3]. Check: `[3+1,3,3]` = [4, 3, 3].
- amount=2, count=4 -> [1, 1, 0, 0]. Check: `[1,1,0,0]` = [1, 1, 0, 0].
- amount=0, count=2 -> [0, 0]. Check: `[0,0]` = [0, 0].

### allocate_weighted

Input: amount | unit: minor units | range: integer 0..=M
Input: weights | unit: relative shares | range: nonempty list; each integer 0..=M; exact sum > 0
Result: minor units per recipient; nonnegative integer list
Formula: quota[i]=amount*weights[i]/sum(weights); use largest remainder as defined above.
Errors: Invalid weights; short output buffer.
Derivation: Floors never exceed the total. Fewer than length(weights) residual units remain; each is assigned once.

- amount=10, weights=[1,2] -> [3, 7]. Check: `[round(F(10,3)),10-round(F(10,3))]` = [3, 7].
- amount=5, weights=[1,1,1] -> [2, 2, 1]. Check: `[1+1,1+1,1]` = [2, 2, 1].
- amount=3, weights=[0,1] -> [0, 3]. Check: `[0,round(F(3))]` = [0, 3].

### allocate_cumulative

Input: amount | unit: minor units | range: integer 0..=M
Input: weights | unit: relative shares | range: nonempty list; each integer 0..=M; exact sum > 0
Result: minor units per recipient; nonnegative integer list
Formula: prefix[0]=0; prefix[k]=floor(amount*sum(weights[0..k])/sum(weights)); result[i]=prefix[i+1]-prefix[i].
Errors: Invalid weights; short output buffer.
Derivation: Successive differences telescope to amount. This policy gives residual units at prefix boundaries.

- amount=10, weights=[1,2] -> [3, 7]. Check: `[10//3,10-10//3]` = [3, 7].
- amount=5, weights=[1,1,1] -> [1, 2, 2]. Check: `[5//3,10//3-5//3,5-10//3]` = [1, 2, 2].
- amount=3, weights=[0,1] -> [0, 3]. Check: `[0,3-0]` = [0, 3].

### allocate_by_capacity

Input: amount | unit: minor units | range: integer 0..=M
Input: capacities | unit: minor units per recipient | range: nonempty list; each integer 0..=M; sum >= amount
Result: minor units per recipient; nonnegative integer list
Formula: remaining=amount; in index order set result[i]=min(capacities[i],remaining), then subtract it from remaining.
Errors: Invalid capacities; total capacity < amount; short output buffer.
Derivation: Greedy filling exhausts exactly the available amount because the capacities cover it.

- amount=10, capacities=[3,8] -> [3, 7]. Check: `[min(3,10),10-3]` = [3, 7].
- amount=2, capacities=[3,8] -> [2, 0]. Check: `[min(3,2),0]` = [2, 0].
- amount=0, capacities=[3,8] -> [0, 0]. Check: `[0,0]` = [0, 0].

### allocate_with_minimums

Input: amount | unit: minor units | range: integer 0..=M
Input: minimums | unit: minor units per recipient | range: nonempty list; each integer 0..=M; sum <= amount
Input: weights | unit: relative shares | range: nonempty list; each integer 0..=M; exact sum > 0
Result: minor units per recipient; nonnegative integer list
Formula: remaining=amount-sum(minimums); extra=allocate_weighted(remaining,weights); result[i]=minimums[i]+extra[i].
Errors: Invalid input; unequal list lengths; minimum sum > amount; short output buffer.
Derivation: Reserve each guaranteed minimum before distributing the conserved remainder.

- amount=10, minimums=[2,2], weights=[1,1] -> [5, 5]. Check: `[2+6//2,2+6//2]` = [5, 5].
- amount=5, minimums=[1,1], weights=[1,1] -> [3, 2]. Check: `[1+2,1+1]` = [3, 2].
- amount=4, minimums=[2,2], weights=[1,2] -> [2, 2]. Check: `[2+0,2+0]` = [2, 2].

### allocate_with_caps

Input: amount | unit: minor units | range: integer 0..=M
Input: caps | unit: minor units per recipient | range: nonempty list; each integer 0..=M; sum >= amount
Input: weights | unit: relative shares | range: same length as caps; each integer 1..=M
Result: minor units per recipient; nonnegative integer list
Formula: Start all active. If any active exact quota remaining*weight/sum(active weights) >= its cap, assign those caps, remove them and repeat. Otherwise apply largest remainder to the active quotas and finish.
Errors: Invalid input; unequal lengths; sum(caps) < amount; short output buffer.
Derivation: Every saturated cap is at most its quota. Removing it leaves a feasible residual problem; final integer shares cannot exceed integer caps.

- amount=10, caps=[2,20], weights=[1,1] -> [2, 8]. Check: `[2,10-2]` = [2, 8].
- amount=5, caps=[9,9], weights=[1,1] -> [3, 2]. Check: `[2+1,2]` = [3, 2].
- amount=9, caps=[2,3,4], weights=[1,2,3] -> [2, 3, 4]. Check: `[2,3,9-2-3]` = [2, 3, 4].

### allocate_fixed_and_weighted

Input: amount | unit: minor units | range: integer 0..=M
Input: fixed | unit: minor units per recipient or unset | range: nonempty list; each set value integer 0..=M; set values sum <= amount
Input: weights | unit: relative shares per recipient | range: same length as fixed; integer 0..=M; unset entries have positive total weight unless residual is zero
Result: minor units per recipient; nonnegative integer list
Formula: Keep set entries. Allocate amount-sum(set entries) among unset entries with allocate_weighted; a zero residual gives zero to each unset entry.
Errors: Invalid input; unequal lengths; nonzero residual with no eligible weight; short output buffer.
Derivation: Fixed commitments are preserved while the remaining amount is conserved separately.

- amount=10, fixed=[4,unset,unset], weights=[0,1,2] -> [4, 2, 4]. Check: `[4,round(F(6,3)),6-round(F(6,3))]` = [4, 2, 4].
- amount=5, fixed=[unset,unset], weights=[1,1] -> [3, 2]. Check: `[2+1,2]` = [3, 2].
- amount=4, fixed=[4,unset], weights=[0,0] -> [4, 0]. Check: `[4,4-4]` = [4, 0].

### allocate_installments

Input: amount | unit: minor units | range: integer 0..=M
Input: count | unit: installments | range: integer 1..=M
Result: minor units per installment; nonnegative integer list
Formula: q=floor(amount/count); first count-1 installments are q; last is amount-(count-1)*q.
Errors: Invalid count; short output buffer.
Derivation: The final settlement collects the residual rather than distributing it to early installments.

- amount=10, count=3 -> [3, 3, 4]. Check: `[10//3,10//3,10-2*(10//3)]` = [3, 3, 4].
- amount=2, count=4 -> [0, 0, 0, 2]. Check: `[0,0,0,2]` = [0, 0, 0, 2].
- amount=0, count=2 -> [0, 0]. Check: `[0,0]` = [0, 0].

### allocate_refund

Input: amount | unit: minor units | range: integer 0..=M
Input: paid | unit: minor units per original payer | range: nonempty list; each integer 0..=M; sum >= amount
Result: refunded minor units per payer; nonnegative integer list
Formula: If amount=0 return zeros; otherwise allocate_weighted(amount,paid).
Errors: Invalid paid values; amount > sum(paid); short output buffer.
Derivation: With amount<=sum(paid), every quota is at most the original integer payment; its ceiling also fits that payment.

- amount=5, paid=[4,6] -> [2, 3]. Check: `[round(F(5)*F(4,10)),5-round(F(5)*F(4,10))]` = [2, 3].
- amount=3, paid=[1,1,1] -> [1, 1, 1]. Check: `[1,1,1]` = [1, 1, 1].
- amount=0, paid=[0,0] -> [0, 0]. Check: `[0,0]` = [0, 0].

### allocation_rounding_adjustments

Input: amount | unit: minor units | range: integer 0..=M
Input: weights | unit: relative shares | range: nonempty list; each integer 0..=M; exact sum > 0
Result: minor units per recipient; exact signed ratio list
Formula: shares=allocate_weighted(amount,weights); result[i]=shares[i]-amount*weights[i]/sum(weights).
Errors: Invalid weights; ratio Overflow; short output buffer.
Derivation: Subtract each exact quota from its conserved integer share. The adjustments sum to zero.

- amount=10, weights=[1,2] -> [-1/3, 1/3]. Check: `[F(3)-F(10,3),F(7)-F(20,3)]` = [-1/3, 1/3].
- amount=5, weights=[1,1] -> [1/2, -1/2]. Check: `[F(3)-F(5,2),F(2)-F(5,2)]` = [1/2, -1/2].
- amount=3, weights=[0,1] -> [0, 0]. Check: `[F(0)-0,F(3)-3]` = [0, 0].

### allocation_reconcile

Input: amount | unit: minor units | range: integer 0..=M
Input: proposed | unit: minor units per recipient | range: nonempty list; each integer 0..=M
Result: minor units per recipient; nonnegative integer list
Formula: Copy proposed. If its sum is smaller than amount, add the whole residual to entry 0. If larger, remove the excess from entries in index order, without making any entry negative.
Errors: Invalid inputs; short output buffer.
Derivation: Adding or removing exactly the residual restores the required total under an explicit priority rule.

- amount=10, proposed=[3,3] -> [7, 3]. Check: `[10-3,3]` = [7, 3].
- amount=5, proposed=[4,4] -> [1, 4]. Check: `[5-4,4]` = [1, 4].
- amount=2, proposed=[1,4] -> [0, 2]. Check: `[0,2-0]` = [0, 2].

### allocation_transfer

Input: shares | unit: minor units per recipient | range: nonempty list; each integer 0..=M; sum <= M
Input: from_index, to_index | unit: zero-based indexes | range: each integer 0..length(shares)-1; indexes differ
Input: transfer | unit: minor units | range: integer 0..=shares[from_index]
Result: minor units per recipient; nonnegative integer list
Formula: Subtract transfer from from_index and add it to to_index; keep all other shares.
Errors: Invalid indexes; same indexes; insufficient source share; short output buffer.
Derivation: The equal subtraction and addition preserve the total and nonnegativity.

- shares=[4,6], from_index=0, to_index=1, transfer=2 -> [2, 8]. Check: `[4-2,10-(4-2)]` = [2, 8].
- shares=[4,6], from_index=1, to_index=0, transfer=6 -> [10, 0]. Check: `[10-0,6-6]` = [10, 0].
- shares=[0,3], from_index=0, to_index=1, transfer=0 -> [0, 3]. Check: `[0-0,3+0]` = [0, 3].

## Part 5: Percentages and discount chains

### percentage_of_amount

Input: amount | unit: minor units | range: signed 64-bit integer
Input: p | unit: percent | range: exact ratio 0..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: minor units; signed integer
Formula: result = R(amount*p/100,mode).
Errors: Invalid percent or mode; Overflow.
Derivation: One percent is one hundredth of the base; multiply before rounding.

- amount=1000, p=15, mode=H -> 150. Check: `round(F(1000)*F(15,100))` = 150.
- amount=5, p=10, mode=H -> 0. Check: `round(F(5,10))` = 0.
- amount=-15, p=10, mode=H -> -2. Check: `round(F(-15,10))` = -2.

### add_percentage

Input: amount | unit: minor units | range: integer 0..=M
Input: p | unit: percent markup | range: exact ratio 0..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: minor units including markup; nonnegative integer
Formula: result = R(amount*(1+p/100),mode).
Errors: Invalid input; Overflow.
Derivation: The total factor is the original whole plus the stated hundredths; round the total once.

- amount=100, p=15, mode=H -> 115. Check: `round(F(100)*F(115,100))` = 115.
- amount=5, p=10, mode=H -> 6. Check: `round(F(55,10))` = 6.
- amount=15, p=10, mode=H -> 16. Check: `round(F(165,10))` = 16.

### subtract_percentage

Input: amount | unit: minor units | range: integer 0..=M
Input: p | unit: percent | range: exact ratio 0..=100
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: discounted minor units; nonnegative integer
Formula: result = R(amount*(1-p/100),mode).
Errors: Invalid input; Overflow.
Derivation: The retained fraction is one minus the discount fraction; round the net once.

- amount=100, p=15, mode=H -> 85. Check: `round(F(100)*F(85,100))` = 85.
- amount=5, p=10, mode=H -> 4. Check: `round(F(45,10))` = 4.
- amount=15, p=10, mode=H -> 14. Check: `round(F(135,10))` = 14.

### percentage_change

Input: old | unit: minor units | range: integer 1..=M
Input: new | unit: minor units | range: integer 0..=M
Result: percent; exact signed ratio
Formula: result = 100*(new-old)/old.
Errors: Invalid old or new; ratio Overflow.
Derivation: The relative change is the change divided by its old base, expressed in hundredths.

- old=100, new=120 -> 20. Check: `100*(F(120,100)-1)` = 20.
- old=200, new=150 -> -25. Check: `100*(F(150,200)-1)` = -25.
- old=3, new=4 -> 100/3. Check: `100*(F(4,3)-1)` = 100/3.

### percentage_of_total

Input: part | unit: minor units | range: integer 0..=M
Input: total | unit: minor units | range: integer 1..=M; part <= total
Result: percent; exact ratio in 0..=100
Formula: result = 100*part/total.
Errors: Invalid input; ratio Overflow.
Derivation: The share divided by the whole gives a fraction; multiplying by 100 changes its unit to percent.

- part=1, total=4 -> 25. Check: `F(1,4)*100` = 25.
- part=1, total=3 -> 100/3. Check: `F(1,3)*100` = 100/3.
- part=0, total=10 -> 0. Check: `F(0,10)*100` = 0.

### reverse_percentage

Input: amount | unit: minor units | range: integer 0..=M
Input: p | unit: percent markup | range: exact ratio 0..=M
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: estimated base in minor units; nonnegative integer
Formula: result = R(amount/(1+p/100),mode).
Errors: Invalid input; Overflow.
Derivation: Divide the observed total by the markup factor. A rounded total can have several original bases.

- amount=115, p=15, mode=H -> 100. Check: `round(F(115)*F(100,115))` = 100.
- amount=6, p=20, mode=H -> 5. Check: `round(F(6)*F(5,6))` = 5.
- amount=1, p=100, mode=H -> 0. Check: `round(F(1,2))` = 0.

### reverse_discount

Input: amount | unit: minor units | range: integer 0..=M
Input: p | unit: percent discount | range: exact ratio 0 <= p < 100
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: estimated original price in minor units; nonnegative integer
Formula: result = R(amount/(1-p/100),mode).
Errors: Invalid input; p=100; Overflow.
Derivation: Divide the retained amount by the retained fraction; this estimates rather than inverts rounded data.

- amount=85, p=15, mode=H -> 100. Check: `round(F(85)*F(100,85))` = 100.
- amount=4, p=20, mode=H -> 5. Check: `round(F(4)*F(5,4))` = 5.
- amount=1, p=50, mode=H -> 2. Check: `round(F(1)*2)` = 2.

### discount_chain_amount

Input: amount | unit: minor units | range: integer 0..=M
Input: discounts | unit: percent per stage | range: list length 0..=M; each exact ratio 0..=100
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: net minor units; nonnegative integer
Formula: result = R(amount*product(1-discounts[i]/100),mode). Empty product is 1.
Errors: Invalid discounts or mode; Overflow.
Derivation: Apply each retained fraction to the previous exact value; round only at the end.

- amount=10000, discounts=[10,20], mode=H -> 7200. Check: `round(F(10000)*F(9,10)*F(4,5))` = 7200.
- amount=101, discounts=[50,50], mode=H -> 25. Check: `round(F(101,4))` = 25.
- amount=7, discounts=[], mode=H -> 7. Check: `round(F(7))` = 7.

### discount_chain_rate

Input: discounts | unit: percent per stage | range: list length 0..=M; each exact ratio 0..=100
Result: equivalent percent discount; exact ratio in 0..=100
Formula: result = 100*(1-product(1-discounts[i]/100)). Empty product is 1.
Errors: Invalid discounts; ratio Overflow.
Derivation: The complement of the retained product is the equivalent single discount fraction.

- discounts=[10,20] -> 28. Check: `100*(1-F(9,10)*F(4,5))` = 28.
- discounts=[50,50] -> 75. Check: `100*(1-F(1,4))` = 75.
- discounts=[] -> 0. Check: `100*(1-F(1))` = 0.

### markup_from_margin

Input: margin | unit: percent of selling price | range: exact ratio 0 <= margin < 100
Result: markup percent of cost; exact nonnegative ratio
Formula: result = 100*margin/(100-margin).
Errors: Invalid margin; ratio Overflow.
Derivation: For price P and cost C, margin=100*(P-C)/P. Solve for (P-C)/C.

- margin=20 -> 25. Check: `100*(F(100,80)-1)` = 25.
- margin=50 -> 100. Check: `100*(F(100,50)-1)` = 100.
- margin=0 -> 0. Check: `100*(F(100,100)-1)` = 0.

### margin_from_markup

Input: markup | unit: percent of cost | range: exact ratio 0..=M
Result: margin percent of selling price; exact nonnegative ratio
Formula: result = 100*markup/(100+markup).
Errors: Invalid markup; ratio Overflow.
Derivation: For P=C*(1+markup/100), divide P-C by P and express in percent.

- markup=25 -> 20. Check: `100*(1-F(100,125))` = 20.
- markup=100 -> 50. Check: `100*(1-F(100,200))` = 50.
- markup=0 -> 0. Check: `100*(1-F(100,100))` = 0.

### price_for_margin

Input: cost | unit: minor units | range: integer 0..=M
Input: margin | unit: percent of selling price | range: exact ratio 0 <= margin < 100
Input: mode | unit: rounding rule | range: one of the seven Mode values
Result: selling price in minor units; nonnegative integer
Formula: result = R(cost/(1-margin/100),mode).
Errors: Invalid input; Overflow.
Derivation: Solve margin=100*(price-cost)/price for the price before the one final rounding.

- cost=80, margin=20, mode=H -> 100. Check: `round(F(80)*F(5,4))` = 100.
- cost=50, margin=50, mode=H -> 100. Check: `round(F(50)*2)` = 100.
- cost=1, margin=20, mode=H -> 1. Check: `round(F(5,4))` = 1.

## Needs a source

- Unicode CLDR currency data: supplementalData.xml, currencyData/fractions.
  The run cannot read this file. Its licence, release and exact revision have not
  been checked. No digits, rounding, cashDigits or cashRounding values are copied.
- currency_minor_units(currency): needs the CLDR currency minor-unit table.
- currency_cash_increment(currency): needs the CLDR cash rounding table and its
  scale interpretation.
- currency_cash_digits(currency): needs the CLDR cash decimal-place table.
- currency_default_rules(currency): needs all table fields and their defaults.
  These lookup functions are deferred and are not function blocks in the parts.
- Jurisdiction-specific tax, mandatory tip, discount order and cash settlement
  rules need an accessible government source for each jurisdiction. None is claimed
  by bill_total, bill_tip or the explicit rounding policies in this list.

The callable functions in the parts take d, increment, mode, charges or rates
from the caller. No currency code selects a hidden table row.
The CLDR reference above is an unread dependency, not a cited source.

## What a later task changes for each new function

This list does not authorize edits to these files. Each implementation task must
name the files it will change. The inventory below comes from this checkout.

- First add an empty module to src/lib.rs in a separate authorized task. Then add
  the function to src/<module>.rs, its export to src/lib.rs, and its Rust test in
  tests/<module>.rs. Start with a failing test. Give the public function its rule,
  errors and tested rustdoc example. Keep no_std, no allocation and no panic.
- Add spec/<function>.yaml. The current example is spec/divide_rounded.yaml:
  signatures, formula, range_note, citations, fixture, validation and types.
  tools/check_specs.py checks the specification files against the public API.
- Add the independent oracle calculation to tools/oracle/gen_fixtures.py. Run
  that generator to write tests/fixtures/values.tsv and tests/fixtures/MANIFEST.
  Never enter or edit fixture values by hand. Add replay coverage in the Rust
  test. A code task must explicitly authorize the oracle and fixture paths.
- If the function has real-number forms, run tools/gen_number_forms.py --write
  <module> and then --join. Edit only formula, example and reason columns in
  docs/number-forms/<module>.tsv. Never edit src/generated/ by hand. Integer-only
  money functions need an explicit form decision in their implementation tasks.
- Add the C export to capi/src/lib.rs and the boundary tests under capi/tests/.
  Run python3 -I tools/gen_capi.py to make capi/include/ricemath_rounding.h.
  Never edit the header by hand. Preserve SAFETY comments at the C boundary.
- Update the affected language implementations, their tests and their function
  lists. The current folders and public entry files are listed below. Every one
  needs an explicit coverage decision. For its registered language folders,
  tools/check_language_functions.py checks coverage and tools/language_gaps.txt
  records current gaps. The other ports have their own gate scripts and tests.
  Do not add a gap as a substitute for a required implementation.

| Folder | Public entry or generated entry | Function list or page |
|---|---|---|
| capi/ | src/lib.rs; generated include/ricemath_rounding.h | docs/c-api.md |
| wasm/ | src/lib.rs; js/index.js; js/index.d.ts | wasm/js/README.md |
| python/ | pyrmathrounding/__init__.py and _lib.py | python/README.md |
| python-pure/ | pyrmathrounding_pure/__init__.py and _core.py | python-pure/README.md |
| go/ | module files such as multiple.go | go/README.md |
| ada/ | src/ricemath_rounding*.ads and .adb | docs/ada.md |
| r/ | R/rounding.R; src/rounding.c; NAMESPACE | r/README.md; r/man/rounding.Rd |
| java/ | src/main/java/com/ricemath/rounding/Rounding.java | java/README.md |
| csharp/ | src/Rounding.cs; src/Native.cs | csharp/README.md |
| fortran/ | src/ricemath_rounding.f90 | fortran/README.md |
| cobol/ | src/rmcobol.c; copy/ declarations | cobol/README.md |
| perl/ | lib/Math/RiceMath/Rounding.pm and Rounding/FFI.pm | docs/perl.md |
| matlab/ | generated/+ricemath/+rounding/ | docs/matlab.md |
| excel/ | src/functions.ts; src/register.ts; src/engine.ts | docs/excel.md |
| excel-xll/ | src/udf_list.h; src/xll.c | docs/excel-xll.md |
| kotlin/ | src/main/kotlin/com/ricemath/rounding/kotlin/Rounding.kt | kotlin/README.md |
| php/ | src/Rounding.php | php/README.md |
| swift/ | Sources/RiceMathRounding/Rounding.swift | swift/README.md |
| vb/ | wrapper project and public declarations under vb/ | vb/README.md |

- Run python3 -I tools/matlab/gen_mex.py after a C header change to refresh
  matlab/generated/. Run node excel/tools/addin.mjs functions-json to refresh
  excel/generated/functions.json when the custom function declarations change.
  Run python3 -I tools/gen_php.py to refresh php/src/declarations.h.
  Read each generator before its next use.
- Extend docs/pages/functions.md with the name, inputs, result, errors and method.
  Update README.md only in a task that names it. Preserve generated sections.
- Write docs/methods/<module>.md with a section per function. Register each
  function as derived or definition in docs/bibliography/functions.d/<writer>.toml.
  The rules and keys are in docs/bibliography/README.md. This task uses no outside
  source. If a later task reads one, check its licence first and add its work to
  docs/bibliography/works.d/<writer>.<key>.toml and its provenance row to
  PROVENANCE.d/<writer>.<key>.md. Do not claim to have read CLDR.
- Use CHANGELOG.d/<writer>.md for the change log. Join parts with
  python3 -I tools/parts.py --write before tools that read joined files. Run
  python3 -I tools/bibliography.py --write and then --check. Never edit a frame
  or commit a joined file. A new gate step, if needed, is its own tools/gate.d/
  part when that folder exists. Keep tools/gate.sh green through merge checks.
- Test each public contract, signed boundaries, exact ties, invalid ranges,
  arithmetic overflow, short buffers, empty lists and deterministic allocation
  ties where applicable. New tests must each finish in under one minute.
