import XCTest

@testable import RiceMathRounding

final class ErrorTests: XCTestCase {
    func testDivisionByZeroIsAnInputError() {
        XCTAssertThrowsError(try divideRounded(1, 0)) { error in
            let detail = error as? RoundingError
            XCTAssertEqual(detail?.kind, .input)
            XCTAssertEqual(detail?.argument, "b")
            XCTAssertFalse(detail?.reason.isEmpty ?? true)
            XCTAssertTrue(detail?.description.contains("input") ?? false)
        }
    }

    func testOverflowAndRecovery() throws {
        XCTAssertThrowsError(try divideRounded(Int64.min, -1)) { error in
            XCTAssertEqual((error as? RoundingError)?.kind, .overflow)
        }
        XCTAssertEqual(try divideRounded(5, 2), 2)
    }

    func testUnsignedRange() throws {
        XCTAssertEqual(try roundSignificant(1.25, figures: 0xffff_ffff), 1.25)
        for invalid in [-1, 0x1_0000_0000] {
            XCTAssertThrowsError(try roundSignificant(1.25, figures: invalid)) { error in
                let detail = error as? RoundingError
                XCTAssertEqual(detail?.kind, .input)
                XCTAssertEqual(detail?.argument, "figures")
            }
        }
    }

    func testFloatText() throws {
        XCTAssertEqual(try writeFixed(Float(2.675), decimals: 2, mode: .halfUp, reading: .shortest), "2.68")
        XCTAssertEqual(try writeScientific(Float(1.25), decimals: 1, mode: .halfEven, reading: .exact), "1.2e0")
        XCTAssertThrowsError(try roundDecimals(Double.nan, decimals: 2)) { error in
            XCTAssertEqual((error as? RoundingError)?.kind, .input)
        }
    }
}
