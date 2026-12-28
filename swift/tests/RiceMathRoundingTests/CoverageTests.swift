import XCTest

@testable import RiceMathRounding

final class CoverageTests: XCTestCase {
    /// The Swift name of a C export: `round_decimals_f32` is `roundDecimals`.
    private func swiftName(_ export: String) -> String {
        var base = export
        if base.hasSuffix("_f32") { base.removeLast(4) }
        let parts = base.split(separator: "_").map(String.init)
        return parts[0] + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
    }

    private func excluded() throws -> [String: String] {
        var result: [String: String] = [:]
        for line in try repositoryText("swift/not-in-this-package.tsv").components(separatedBy: "\n")
        where !line.isEmpty && !line.hasPrefix("#") {
            let cols = line.components(separatedBy: "\t")
            XCTAssertEqual(cols.count, 2, "bad line: \(line)")
            result[cols[0]] = cols.last
        }
        return result
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let exports = try headerExports()
        XCTAssertFalse(exports.isEmpty, "no function found in the C headers")
        let wrapper = try repositoryText("swift/Sources/RiceMathRounding/Rounding.swift")
        let page = try repositoryText("swift/README.md")
        let excluded = try excluded()
        for export in exports {
            if let reason = excluded["rm_rounding_" + export] {
                XCTAssertTrue(page.contains("Unsupported: `rm_rounding_\(export)`: "),
                              "page lacks the reason of \(export)")
                print("not in this package: rm_rounding_\(export): \(reason)")
            } else {
                XCTAssertTrue(wrapper.contains("rm_rounding_\(export)("),
                              "no Swift call and no reason for rm_rounding_\(export)")
            }
            XCTAssertTrue(page.contains("`\(swiftName(export))("), "page lacks \(swiftName(export))")
        }
    }

    func testPageHasItsSections() throws {
        let page = try repositoryText("swift/README.md")
        for part in ["<!-- user-page -->", "## Errors", "## Functions", "## Release notes"] {
            XCTAssertTrue(page.contains(part), part)
        }
        XCTAssertFalse(page.contains("<!-- package: in preparation -->"))
    }
}
