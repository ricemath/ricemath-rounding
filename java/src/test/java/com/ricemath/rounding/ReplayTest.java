package com.ricemath.rounding;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Plain Java checks of the public binding. */
public final class ReplayTest {
    private ReplayTest() { }

    /** Run coverage, fixtures, errors, and four concurrent callers.
     * @param args optional --coverage-only to check the header and page without loading native code
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        coverage();
        if (args.length == 1 && args[0].equals("--coverage-only")) {
            System.out.println("Java PASS: coverage");
            return;
        }
        List<String> rows = Files.readAllLines(Path.of("tests/fixtures/values.tsv"));
        long start = System.nanoTime();
        for (String row : rows.subList(2, rows.size())) {
            replay(row);
        }
        errors();
        floatTextReference();
        try (var pool = Executors.newFixedThreadPool(4)) {
            Callable<Void> work = () -> {
                for (int i = 2; i < rows.size(); i += Math.max(1, rows.size() / 400)) {
                    replay(rows.get(i));
                }
                return null;
            };
            for (var result : pool.invokeAll(List.of(work, work, work, work))) {
                result.get();
            }
        }
        check(System.nanoTime() - start < 60_000_000_000L, "tests exceeded one minute");
        System.out.println("Java PASS: coverage, " + (rows.size() - 2)
                + " fixtures, C float text, errors, 4 threads");
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_rounding.h"));
        String page = Files.readString(Path.of("java/README.md"));
        var matcher = Pattern.compile("int32_t rm_rounding_(\\w+)\\(").matcher(header);
        int count = 0;
        while (matcher.find()) {
            count++;
            String export = matcher.group(1);
            boolean f32 = export.endsWith("_f32");
            String base = f32 ? export.substring(0, export.length() - 4) : export;
            String[] parts = base.split("_");
            StringBuilder name = new StringBuilder(parts[0]);
            for (int i = 1; i < parts.length; i++) {
                name.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
            }
            Class<?> floating = f32 ? float.class : double.class;
            Class<?>[] parameters = switch (base) {
                case "divide_rounded" -> new Class<?>[] {long.class, long.class, Rounding.Mode.class};
                case "round_decimals" -> new Class<?>[] {
                    floating, int.class, Rounding.Mode.class, Rounding.Reading.class};
                case "round_to_multiple" -> new Class<?>[] {
                    floating, floating, Rounding.Mode.class, Rounding.Reading.class};
                default -> new Class<?>[] {
                    floating, long.class, Rounding.Mode.class, Rounding.Reading.class};
            };
            try {
                Rounding.class.getMethod(name.toString(), parameters);
            } catch (NoSuchMethodException missing) {
                check(page.contains("Unsupported: `rm_rounding_" + export + "`: "), export);
                continue;
            }
            check(page.contains("`" + name + "("), "page missing " + name);
        }
        check(count > 0, "empty header coverage");
        check(page.contains("<!-- user-page -->") && page.contains("## Errors")
                && page.contains("## Release notes"), "page sections");
    }

    private static double number(String text) {
        return switch (text) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(text);
        };
    }

    private static Object call(String function, String[] a) {
        if (function.equals("divide_rounded")) {
            return Rounding.divideRounded(Long.parseLong(a[0]), Long.parseLong(a[1]), mode(a[2]));
        }
        if (function.startsWith("format_")) {
            return function.equals("format_fixed")
                    ? Rounding.writeFixed(number(a[0]), Long.parseLong(a[1]), mode(a[2]), reading(a[3]))
                    : Rounding.writeScientific(number(a[0]), Long.parseLong(a[1]), mode(a[2]), reading(a[3]));
        }
        boolean single = a[0].equals("f32");
        double x = number(a[1]);
        var m = mode(a[3]);
        var r = reading(a[4]);
        // Separate branches preserve the float overload and its return type.
        if (single) {
            return switch (function) {
                case "round_decimals" -> Rounding.roundDecimals((float) x, Integer.parseInt(a[2]), m, r);
                case "round_significant" -> Rounding.roundSignificant((float) x, Long.parseLong(a[2]), m, r);
                case "round_to_multiple" -> Rounding.roundToMultiple((float) x, (float) number(a[2]), m, r);
                default -> throw new AssertionError(function);
            };
        }
        return switch (function) {
            case "round_decimals" -> Rounding.roundDecimals(x, Integer.parseInt(a[2]), m, r);
            case "round_significant" -> Rounding.roundSignificant(x, Long.parseLong(a[2]), m, r);
            case "round_to_multiple" -> Rounding.roundToMultiple(x, number(a[2]), m, r);
            default -> throw new AssertionError(function);
        };
    }

    private static Rounding.Mode mode(String value) {
        return Rounding.Mode.valueOf(value.toUpperCase(Locale.ROOT));
    }

    private static Rounding.Reading reading(String value) {
        return Rounding.Reading.valueOf(value.toUpperCase(Locale.ROOT));
    }

    private static void replay(String row) {
        if (row.isEmpty()) {
            return;
        }
        String[] cols = row.split("\t", -1);
        String[] args = cols[1].split(";");
        Object actual;
        try {
            actual = call(cols[0], args);
        } catch (RoundingException e) {
            check(e.kind().name().equalsIgnoreCase(cols[2])
                    && !e.argument().isEmpty() && !e.reason().isEmpty(), row + ": " + e);
            return;
        }
        check(cols[2].isEmpty(), "missing error: " + row);
        if (actual instanceof Float f) {
            check(Float.floatToRawIntBits(f) == Float.floatToRawIntBits((float) number(cols[3])), row);
        } else if (actual instanceof Double d) {
            check(Double.doubleToRawLongBits(d) == Double.doubleToRawLongBits(number(cols[3])), row);
        } else {
            check(actual.toString().equals(cols[3]), row + ": " + actual);
        }
    }

    private static void floatTextReference() throws Exception {
        Process process = new ProcessBuilder("target/java-c-reference").start();
        // Drain while the producer runs: the reference text exceeds pipe capacity.
        try (var reader = process.inputReader(StandardCharsets.US_ASCII)) {
            String row;
            int count = 0;
            while ((row = reader.readLine()) != null) {
                String[] columns = row.split("\\t", -1);
                float x = Float.intBitsToFloat(Integer.parseUnsignedInt(columns[1]));
                long digits = Long.parseLong(columns[2]);
                var mode = Rounding.Mode.values()[Integer.parseInt(columns[3])];
                var reading = Rounding.Reading.values()[Integer.parseInt(columns[4])];
                String actual = columns[0].equals("0")
                        ? Rounding.writeFixed(x, digits, mode, reading)
                        : Rounding.writeScientific(x, digits, mode, reading);
                check(actual.equals(columns[5]), "C float text: " + row);
                count++;
            }
            check(count == 588, "C reference row count");
        }
        check(process.waitFor() == 0, "C reference failed");
    }

    private static void errors() {
        try {
            Rounding.divideRounded(1, 0, Rounding.Mode.HALF_EVEN);
            throw new AssertionError("missing error");
        } catch (RoundingException e) {
            check(e.kind() == RoundingException.Kind.INPUT && e.argument().equals("b")
                    && !e.reason().isEmpty() && e.getMessage().contains("INPUT"), "error detail");
        }
        try {
            Rounding.divideRounded(Long.MIN_VALUE, -1, Rounding.Mode.HALF_EVEN);
            throw new AssertionError("missing overflow");
        } catch (RoundingException e) {
            check(e.kind() == RoundingException.Kind.OVERFLOW, "overflow kind");
        }
        check(Rounding.divideRounded(5, 2, Rounding.Mode.HALF_EVEN) == 2, "recovery");
        check(Rounding.roundSignificant(1.25, 0xffff_ffffL,
                Rounding.Mode.HALF_EVEN, Rounding.Reading.EXACT) == 1.25, "uint32 maximum");
        for (long invalid : new long[] {-1, 0x1_0000_0000L}) {
            try {
                Rounding.roundSignificant(1.25, invalid,
                        Rounding.Mode.HALF_EVEN, Rounding.Reading.EXACT);
                throw new AssertionError("missing unsigned range error");
            } catch (RoundingException e) {
                check(e.kind() == RoundingException.Kind.INPUT
                        && e.argument().equals("figures"), "unsigned range");
            }
        }
        try {
            Rounding.roundDecimals(1.25, 2, null, Rounding.Reading.EXACT);
            throw new AssertionError("missing null mode error");
        } catch (NullPointerException e) {
            check(e.getMessage().equals("mode"), "null mode");
        }
        check(Rounding.writeFixed(2.675f, 2, Rounding.Mode.HALF_UP, Rounding.Reading.SHORTEST)
                .equals("2.68"), "f32 text");
        check(Rounding.writeScientific(1.25f, 1, Rounding.Mode.HALF_EVEN, Rounding.Reading.EXACT)
                .equals("1.2e0"), "f32 scientific");
    }

    private static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }
}
