import com.ricemath.rounding.kotlin.*
import java.io.File
import java.util.Locale

private fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(export: String): String {
    val parts = export.removeSuffix("_f32").split("_")
    return parts[0] + parts.drop(1).joinToString("") { p -> p.replaceFirstChar { it.uppercase() } }
}

private fun headerExports(): List<String> {
    val header = File("capi/include/ricemath_rounding.h").readText()
    return Regex("""rm_rounding_(\w+)\(""").findAll(header).map { it.groupValues[1] }.toList()
}

private fun coverage() {
    val exports = headerExports()
    check(exports.isNotEmpty(), "no function found in the C headers")
    val wrapper = File("kotlin/src/main/kotlin/com/ricemath/rounding/kotlin").walk()
        .filter { it.extension == "kt" }.joinToString("\n") { it.readText() }
    val reasons = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }
        .associate { line -> line.substringBefore('\t') to line.substringAfter('\t', "") }
    for (export in exports) {
        val name = camel(export)
        val called = Regex("""JavaRounding\.""" + name + """\(""").containsMatchIn(wrapper)
        val listed = reasons.keys.any { it == export || it == "rm_rounding_$export" }
        check(called || listed, "no Kotlin call and no line in not-in-this-package.tsv: $export")
    }
    val page = File("kotlin/README.md").readText()
    for (export in exports) {
        val name = camel(export)
        val listed = reasons.keys.any { it == export || it == "rm_rounding_$export" }
        check(page.contains("`$name(") || listed, "page has no line for $name")
    }
    println("Kotlin coverage: ok, ${exports.size} header functions checked")
}

private fun number(text: String): Double = when (text) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> text.toDouble()
}

private fun mode(v: String) = Mode.valueOf(v.uppercase(Locale.ROOT))
private fun reading(v: String) = Reading.valueOf(v.uppercase(Locale.ROOT))

private val seen = sortedSetOf<String>()

private fun call(function: String, a: List<String>): Any {
    if (function == "divide_rounded") {
        seen += "divide_rounded"
        return divideRounded(a[0].toLong(), a[1].toLong(), mode(a[2]))
    }
    if (function.startsWith("format_")) {
        val fixed = function == "format_fixed"
        seen += if (fixed) "write_fixed" else "write_scientific"
        return if (fixed) writeFixed(number(a[0]), a[1].toLong(), mode(a[2]), reading(a[3]))
        else writeScientific(number(a[0]), a[1].toLong(), mode(a[2]), reading(a[3]))
    }
    val single = a[0] == "f32"
    val x = number(a[1])
    val m = mode(a[3])
    val r = reading(a[4])
    seen += function + if (single) "_f32" else ""
    if (single) {
        return when (function) {
            "round_decimals" -> roundDecimals(x.toFloat(), a[2].toInt(), m, r)
            "round_significant" -> roundSignificant(x.toFloat(), a[2].toLong(), m, r)
            "round_to_multiple" -> roundToMultiple(x.toFloat(), number(a[2]).toFloat(), m, r)
            else -> throw AssertionError(function)
        }
    }
    return when (function) {
        "round_decimals" -> roundDecimals(x, a[2].toInt(), m, r)
        "round_significant" -> roundSignificant(x, a[2].toLong(), m, r)
        "round_to_multiple" -> roundToMultiple(x, number(a[2]), m, r)
        else -> throw AssertionError(function)
    }
}

private fun replayRow(row: String) {
    if (row.isEmpty()) return
    val cols = row.split("\t")
    val actual = try {
        call(cols[0], cols[1].split(";"))
    } catch (e: RoundingException) {
        check(e.kind().name.equals(cols[2], ignoreCase = true) && e.argument().isNotEmpty() && e.reason().isNotEmpty(), "$row: $e")
        return
    }
    check(cols[2].isEmpty(), "missing error: $row")
    when (actual) {
        is Float -> check(actual.toRawBits() == number(cols[3]).toFloat().toRawBits(), row)
        is Double -> check(actual.toRawBits() == number(cols[3]).toRawBits(), row)
        else -> check(actual.toString() == cols[3], "$row: $actual")
    }
}

private fun replay() {
    val rows = File("tests/fixtures/values.tsv").readLines()
    for (row in rows.drop(2)) replayRow(row)
    var count = 0
    // The gate writes this file with the C reference program: float text, 588 rows.
    for (row in File("target/kotlin/c-reference.tsv").readLines()) {
        val c = row.split("\t")
        val x = Float.fromBits(c[1].toUInt().toInt())
        val digits = c[2].toLong()
        val m = Mode.values()[c[3].toInt()]
        val r = Reading.values()[c[4].toInt()]
        seen += if (c[0] == "0") "write_fixed_f32" else "write_scientific_f32"
        val actual = if (c[0] == "0") writeFixed(x, digits, m, r) else writeScientific(x, digits, m, r)
        check(actual == c[5], "C float text: $row")
        count++
    }
    check(count > 0, "the C float text reference is empty")
    for (export in headerExports()) {
        if (export !in seen) println("Kotlin replay: no replay data for $export (the Java tests have none)")
    }
    println("Kotlin replay: ok, ${rows.size - 2} fixture rows, $count C float text rows")
}

private fun errors() {
    try {
        divideRounded(1, 0)
        throw AssertionError("missing error")
    } catch (e: RoundingException) {
        check(e.kind() == RoundingException.Kind.INPUT && e.argument() == "b" && e.reason().isNotEmpty(), "error detail")
    }
    try {
        divideRounded(Long.MIN_VALUE, -1)
        throw AssertionError("missing overflow")
    } catch (e: RoundingException) {
        check(e.kind() == RoundingException.Kind.OVERFLOW, "overflow kind")
    }
    check(divideRounded(5, 2) == 2L, "recovery")
    check(roundSignificant(1.25, 0xffff_ffffL) == 1.25, "uint32 maximum")
    for (invalid in longArrayOf(-1, 0x1_0000_0000L)) {
        try {
            roundSignificant(1.25, invalid)
            throw AssertionError("missing unsigned range error")
        } catch (e: RoundingException) {
            check(e.kind() == RoundingException.Kind.INPUT && e.argument() == "figures", "unsigned range")
        }
    }
    check(writeFixed(2.675f, 2, Mode.HALF_UP, Reading.SHORTEST) == "2.68", "f32 text")
    check(writeScientific(1.25f, 1) == "1.2e0", "f32 scientific")
    check(roundDecimals(2.5, 0) == 2.0, "default arguments")
    println("Kotlin errors: ok")
}

private fun page() {
    val text = File("kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->"), "page is in preparation")
    for (part in listOf("<!-- user-page -->", "## Install", "## Example", "## Errors", "## Functions", "## Release notes")) {
        check(text.contains(part), "page lacks $part")
    }
    println("Kotlin page: ok")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
