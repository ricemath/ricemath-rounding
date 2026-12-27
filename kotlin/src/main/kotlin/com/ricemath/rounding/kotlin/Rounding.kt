package com.ricemath.rounding.kotlin

import com.ricemath.rounding.Rounding as JavaRounding

/** The rounding rule. Same type as the Java package. */
typealias Mode = JavaRounding.Mode

/** The decimal reading of a binary float. Same type as the Java package. */
typealias Reading = JavaRounding.Reading

/** The error of a rejected input. Read `kind`, `argument` and `reason`. */
typealias RoundingException = com.ricemath.rounding.RoundingException

/**
 * Rounds [x] to [decimals] decimal places. A negative count rounds to tens, hundreds and so on.
 * @return the nearest `Double` to the decimal result
 */
fun roundDecimals(x: Double, decimals: Int, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): Double =
    JavaRounding.roundDecimals(x, decimals, mode, reading)

/** Same as the `Double` form, for a `Float`. @return the nearest `Float` to the decimal result */
fun roundDecimals(x: Float, decimals: Int, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): Float =
    JavaRounding.roundDecimals(x, decimals, mode, reading)

/** Rounds [x] to [figures] significant figures (1 to 4294967295). @return a `Double` */
fun roundSignificant(x: Double, figures: Long, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): Double =
    JavaRounding.roundSignificant(x, figures, mode, reading)

/** Same as the `Double` form, for a `Float`. @return a `Float` */
fun roundSignificant(x: Float, figures: Long, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): Float =
    JavaRounding.roundSignificant(x, figures, mode, reading)

/** Rounds [x] to the nearest multiple of [step]. [step] is finite and greater than zero. @return a `Double` */
fun roundToMultiple(x: Double, step: Double, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): Double =
    JavaRounding.roundToMultiple(x, step, mode, reading)

/** Same as the `Double` form, for a `Float`. @return a `Float` */
fun roundToMultiple(x: Float, step: Float, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): Float =
    JavaRounding.roundToMultiple(x, step, mode, reading)

/** Writes [x] as fixed decimal text with [decimals] places (0 to 1100). Trailing zeros stay. @return text */
fun writeFixed(x: Double, decimals: Long, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): String =
    JavaRounding.writeFixed(x, decimals, mode, reading)

/** Same as the `Double` form, for a `Float`. @return text */
fun writeFixed(x: Float, decimals: Long, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): String =
    JavaRounding.writeFixed(x, decimals, mode, reading)

/** Writes [x] in scientific notation with [decimals] places after the first digit, such as `1.23e3`. @return text */
fun writeScientific(x: Double, decimals: Long, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): String =
    JavaRounding.writeScientific(x, decimals, mode, reading)

/** Same as the `Double` form, for a `Float`. @return text */
fun writeScientific(x: Float, decimals: Long, mode: Mode = Mode.HALF_EVEN, reading: Reading = Reading.EXACT): String =
    JavaRounding.writeScientific(x, decimals, mode, reading)

/** Divides [a] by the nonzero [b] and rounds the quotient to a whole number. @return a `Long` */
fun divideRounded(a: Long, b: Long, mode: Mode = Mode.HALF_EVEN): Long =
    JavaRounding.divideRounded(a, b, mode)
