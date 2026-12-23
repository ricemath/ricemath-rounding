package com.ricemath.rounding;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.util.Objects;

/** Decimal rounding through the C library. Each call owns its native buffers.
 * Example: {@code roundDecimals(2.5, 0, Mode.HALF_EVEN, Reading.EXACT)} gives 2.0.
 * Calls are safe from concurrent threads.
 */
public final class Rounding {
    private Rounding() { }

    /** The rounding rule. */
    public enum Mode {
        /** Nearest; ties go to even. */ HALF_EVEN,
        /** Nearest; ties go away from zero. */ HALF_UP,
        /** Nearest; ties go toward zero. */ HALF_DOWN,
        /** Away from zero. */ UP,
        /** Toward zero. */ DOWN,
        /** Toward positive infinity. */ CEILING,
        /** Toward negative infinity. */ FLOOR
    }

    /** The decimal interpretation of a binary float. */
    public enum Reading {
        /** The exact binary value. */ EXACT,
        /** The shortest decimal text that gives the same float. */ SHORTEST
    }

    /** Round to decimal places from -1100 to 1100; negative places select tens and hundreds.
     * Example: {@code roundDecimals(2.5, 0, Mode.HALF_EVEN, Reading.EXACT)}.
     * @param x finite input value
     * @param decimals dimensionless digit count
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded value in the units of x; zero keeps its sign
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static double roundDecimals(double x, int decimals, Mode mode, Reading reading) {
        return scalar("round_decimals", Double.valueOf(x), decimals, mode, reading).doubleValue();
    }

    /** Round to decimal places from -1100 to 1100; negative places select tens and hundreds.
     * Example: {@code roundDecimals(2.5f, 0, Mode.HALF_EVEN, Reading.EXACT)}.
     * @param x finite input value
     * @param decimals dimensionless digit count
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded value in the units of x; zero keeps its sign
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static float roundDecimals(float x, int decimals, Mode mode, Reading reading) {
        return scalar("round_decimals_f32", Float.valueOf(x), decimals, mode, reading).floatValue();
    }

    /** Round to a positive count of significant digits, at most 4294967295.
     * Example: {@code roundSignificant(1.25, 2, Mode.HALF_EVEN, Reading.EXACT)}.
     * @param x finite input value
     * @param figures dimensionless digit count
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded value in the units of x; zero keeps its sign
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static double roundSignificant(double x, long figures, Mode mode, Reading reading) {
        int count = unsigned(figures, "figures");
        return scalar("round_significant", Double.valueOf(x), count, mode, reading).doubleValue();
    }

    /** Round to a positive count of significant digits, at most 4294967295.
     * Example: {@code roundSignificant(1.25f, 2, Mode.HALF_EVEN, Reading.EXACT)}.
     * @param x finite input value
     * @param figures dimensionless digit count
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded value in the units of x; zero keeps its sign
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static float roundSignificant(float x, long figures, Mode mode, Reading reading) {
        int count = unsigned(figures, "figures");
        return scalar("round_significant_f32", Float.valueOf(x), count, mode, reading).floatValue();
    }

    /** Round to a finite positive step in the same units as x.
     * Example: {@code roundToMultiple(1.25, 0.5, Mode.HALF_EVEN, Reading.EXACT)}.
     * @param x finite input value
     * @param step step, in the units of x
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded value in the units of x; zero keeps its sign
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static double roundToMultiple(double x, double step, Mode mode, Reading reading) {
        return scalar("round_to_multiple", Double.valueOf(x), step, mode, reading).doubleValue();
    }

    /** Round to a finite positive step in the same units as x.
     * Example: {@code roundToMultiple(1.25f, 0.5f, Mode.HALF_EVEN, Reading.EXACT)}.
     * @param x finite input value
     * @param step step, in the units of x
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded value in the units of x; zero keeps its sign
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static float roundToMultiple(float x, float step, Mode mode, Reading reading) {
        return scalar("round_to_multiple_f32", Float.valueOf(x), step, mode, reading).floatValue();
    }

    /** Write fixed ASCII text with 0 to 1100 places after the point. Trailing zeros stay.
     * Example: {@code writeFixed(2.675, 2, Mode.HALF_UP, Reading.SHORTEST)}.
     * @param x finite input value
     * @param decimals dimensionless digit count
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded text
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static String writeFixed(double x, long decimals, Mode mode, Reading reading) {
        int count = unsigned(decimals, "decimals");
        return text("write_fixed", Double.valueOf(x), count, mode, reading);
    }

    /** Write fixed ASCII text with 0 to 1100 places after the point. Trailing zeros stay.
     * Example: {@code writeFixed(2.675f, 2, Mode.HALF_UP, Reading.SHORTEST)}.
     * @param x finite input value
     * @param decimals dimensionless digit count
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded text
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static String writeFixed(float x, long decimals, Mode mode, Reading reading) {
        int count = unsigned(decimals, "decimals");
        return text("write_fixed_f32", Float.valueOf(x), count, mode, reading);
    }

    /** Write scientific ASCII text with 0 to 1100 mantissa places and an exponent after e.
     * Example: {@code writeScientific(1.25, 1, Mode.HALF_EVEN, Reading.EXACT)}.
     * @param x finite input value
     * @param decimals dimensionless digit count
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded text
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static String writeScientific(double x, long decimals, Mode mode, Reading reading) {
        int count = unsigned(decimals, "decimals");
        return text("write_scientific", Double.valueOf(x), count, mode, reading);
    }

    /** Write scientific ASCII text with 0 to 1100 mantissa places and an exponent after e.
     * Example: {@code writeScientific(1.25f, 1, Mode.HALF_EVEN, Reading.EXACT)}.
     * @param x finite input value
     * @param decimals dimensionless digit count
     * @param mode rounding rule
     * @param reading decimal interpretation
     * @return rounded text
     * @throws RoundingException if input is invalid or the result overflows
     * @throws NullPointerException if mode or reading is null
     */
    public static String writeScientific(float x, long decimals, Mode mode, Reading reading) {
        int count = unsigned(decimals, "decimals");
        return text("write_scientific_f32", Float.valueOf(x), count, mode, reading);
    }

    /** Divide whole numbers and round using the exact remainder.
     * Example: {@code divideRounded(5, 2, Mode.HALF_EVEN)} gives 2.
     * @param a dividend
     * @param b nonzero divisor
     * @param mode rounding rule
     * @return rounded whole quotient
     * @throws RoundingException if b is zero or the result overflows
     * @throws NullPointerException if mode is null
     */
    public static long divideRounded(long a, long b, Mode mode) {
        Objects.requireNonNull(mode, "mode");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment detail = arena.allocate(116, 4);
            NativeLibrary.call("divide_rounded", detail, a, b, mode.ordinal(), out, detail);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    private static int unsigned(long value, String name) {
        if (value < 0 || value > 0xffff_ffffL) {
            throw new RoundingException(RoundingException.Kind.INPUT, name,
                    "must be an unsigned 32-bit count");
        }
        return (int) value;
    }

    private static Number scalar(String name, Number x, Number count, Mode mode, Reading reading) {
        Objects.requireNonNull(mode, "mode");
        Objects.requireNonNull(reading, "reading");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(116, 4);
            if (x instanceof Float) {
                MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
                NativeLibrary.call(name, detail, x, count, mode.ordinal(), reading.ordinal(), out, detail);
                return out.get(ValueLayout.JAVA_FLOAT, 0);
            }
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            NativeLibrary.call(name, detail, x, count, mode.ordinal(), reading.ordinal(), out, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    private static String text(String name, Number x, int count, Mode mode, Reading reading) {
        Objects.requireNonNull(mode, "mode");
        Objects.requireNonNull(reading, "reading");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(116, 4);
            MemorySegment needed = arena.allocate(NativeLibrary.SIZE);
            NativeLibrary.call(name, detail, x, count, mode.ordinal(), reading.ordinal(),
                    MemorySegment.NULL, NativeLibrary.size(0), needed, detail);
            long size = NativeLibrary.size(needed);
            MemorySegment out = arena.allocate(Math.max(1, size));
            NativeLibrary.call(name, detail, x, count, mode.ordinal(), reading.ordinal(),
                    out, NativeLibrary.size(size), needed, detail);
            return new String(out.asSlice(0, size).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.US_ASCII);
        }
    }
}
