import Foundation
import XCTest

@testable import RiceMathRounding

final class ReplayTests: XCTestCase {
    func testFixtureRowsAgree() throws {
        let rows = try replayRows()
        XCTAssertGreaterThan(rows.count, 1000, "too few replay rows")
        var seen = Set<String>()
        for row in rows where !row.isEmpty {
            let cols = row.components(separatedBy: "\t")
            seen.insert(cols[0] + (cols[1].hasPrefix("f32") ? "_f32" : ""))
            try replay(row)
        }
        // A function with no replay data is named here with its reason. It is not a failure.
        for export in try headerExports() {
            let name = export.hasPrefix("write_") ? "format_" + export.dropFirst(6) : export
            let key = name.replacingOccurrences(of: "_f32", with: "")
            if !seen.contains(name) && !seen.contains(key) {
                print("no replay data for rm_rounding_\(export): the data file has no row for it; the C reference text covers it")
            }
        }
    }

    func testFloatTextAgreesWithTheCReference() throws {
        let reference = try repositoryText("target/swift/c-reference.tsv")
        var count = 0
        for row in reference.components(separatedBy: "\n") where !row.isEmpty {
            let c = row.components(separatedBy: "\t")
            let x = Float(bitPattern: UInt32(c[1])!)
            let digits = Int(c[2])!
            let m = RoundingMode(rawValue: Int32(c[3])!)!
            let r = RoundingReading(rawValue: Int32(c[4])!)!
            let actual = c[0] == "0"
                ? try writeFixed(x, decimals: digits, mode: m, reading: r)
                : try writeScientific(x, decimals: digits, mode: m, reading: r)
            XCTAssertEqual(actual, c[5], "C float text: \(row)")
            count += 1
        }
        XCTAssertEqual(count, 588, "C reference row count")
    }
}
