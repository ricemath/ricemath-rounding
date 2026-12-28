import Dispatch
import Foundation
import XCTest

@testable import RiceMathRounding

final class ThreadTests: XCTestCase {
    func testFourThreadsReplay() throws {
        let rows = try replayRows()
        let step = max(1, rows.count / 400)
        let sampled = stride(from: 0, to: rows.count, by: step).map { rows[$0] }
        XCTAssertFalse(sampled.isEmpty)
        let failures = LockedCounter()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for row in sampled where !row.isEmpty {
                do {
                    try replay(row)
                } catch {
                    failures.add()
                }
            }
        }
        XCTAssertEqual(failures.value, 0)
    }
}

final class LockedCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() { lock.withLock { count += 1 } }
    var value: Int { lock.withLock { count } }
}
