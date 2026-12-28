import Foundation
import XCTest

@testable import RiceMathRounding

/// The root of the repository, found from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read a text file of the repository. A missing file is a failure.
func repositoryText(_ path: String) throws -> String {
    try String(contentsOf: repositoryRoot.appendingPathComponent(path), encoding: .utf8)
}

/// The export names of the C headers, such as `round_decimals_f32`.
func headerExports() throws -> [String] {
    let header = try repositoryText("capi/include/ricemath_rounding.h")
    let pattern = try NSRegularExpression(pattern: #"int32_t rm_rounding_(\w+)\("#)
    let range = NSRange(header.startIndex..., in: header)
    return pattern.matches(in: header, range: range).compactMap { match in
        Range(match.range(at: 1), in: header).map { String(header[$0]) }
    }
}

func number(_ text: String) -> Double {
    switch text {
    case "nan": return Double.nan
    case "inf": return Double.infinity
    case "-inf": return -Double.infinity
    default: return Double(text)!
    }
}

func mode(_ text: String) -> RoundingMode {
    switch text {
    case "half_even": return .halfEven
    case "half_up": return .halfUp
    case "half_down": return .halfDown
    case "up": return .up
    case "down": return .down
    case "ceiling": return .ceiling
    case "floor": return .floor
    default: fatalError("unknown mode \(text)")
    }
}

func reading(_ text: String) -> RoundingReading {
    text == "shortest" ? .shortest : .exact
}

/// The result of one replay row.
enum Outcome {
    case double(Double)
    case float(Float)
    case int(Int64)
    case text(String)
}

/// Call the function of a data row.
func call(_ function: String, _ a: [String]) throws -> Outcome {
    if function == "divide_rounded" {
        return .int(try divideRounded(Int64(a[0])!, Int64(a[1])!, mode: mode(a[2])))
    }
    if function.hasPrefix("format_") {
        let x = number(a[0])
        let digits = Int(a[1])!
        return .text(
            function == "format_fixed"
                ? try writeFixed(x, decimals: digits, mode: mode(a[2]), reading: reading(a[3]))
                : try writeScientific(x, decimals: digits, mode: mode(a[2]), reading: reading(a[3])))
    }
    let single = a[0] == "f32"
    let x = number(a[1])
    let m = mode(a[3])
    let r = reading(a[4])
    switch (function, single) {
    case ("round_decimals", true):
        return .float(try roundDecimals(Float(x), decimals: Int32(a[2])!, mode: m, reading: r))
    case ("round_decimals", false):
        return .double(try roundDecimals(x, decimals: Int32(a[2])!, mode: m, reading: r))
    case ("round_significant", true):
        return .float(try roundSignificant(Float(x), figures: Int(a[2])!, mode: m, reading: r))
    case ("round_significant", false):
        return .double(try roundSignificant(x, figures: Int(a[2])!, mode: m, reading: r))
    case ("round_to_multiple", true):
        return .float(try roundToMultiple(Float(x), step: Float(number(a[2])), mode: m, reading: r))
    case ("round_to_multiple", false):
        return .double(try roundToMultiple(x, step: number(a[2]), mode: m, reading: r))
    default:
        fatalError("unknown function \(function)")
    }
}

func kindName(_ kind: RoundingErrorKind) -> String {
    switch kind {
    case .input: return "input"
    case .length: return "length"
    case .overflow: return "overflow"
    case .null: return "null"
    case .internal: return "internal"
    }
}

/// Compare one data row with the library. The tolerance is the bit pattern, as in the Java test.
func replay(_ row: String) throws {
    if row.isEmpty { return }
    let cols = row.components(separatedBy: "\t")
    let args = cols[1].components(separatedBy: ";")
    let actual: Outcome
    do {
        actual = try call(cols[0], args)
    } catch let error as RoundingError {
        XCTAssertEqual(kindName(error.kind), cols[2], row)
        XCTAssertFalse(error.argument.isEmpty || error.reason.isEmpty, row)
        return
    }
    XCTAssertEqual(cols[2], "", "missing error: \(row)")
    switch actual {
    case .float(let value):
        XCTAssertEqual(value.bitPattern, Float(number(cols[3])).bitPattern, row)
    case .double(let value):
        XCTAssertEqual(value.bitPattern, number(cols[3]).bitPattern, row)
    case .int(let value):
        XCTAssertEqual(String(value), cols[3], row)
    case .text(let value):
        XCTAssertEqual(value, cols[3], row)
    }
}

/// The data rows of the replay file, without the two header lines.
func replayRows() throws -> [String] {
    let lines = try repositoryText("tests/fixtures/values.tsv").components(separatedBy: "\n")
    return Array(lines.dropFirst(2))
}
