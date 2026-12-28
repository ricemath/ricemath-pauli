import XCTest

@testable import RiceMathPauli

/// Four threads call the library at the same time and get the same results.
final class ThreadTests: XCTestCase {
    func testFourThreads() async throws {
        let expected = try Pauli.applyH(try Pauli.tableauIdentity(3), 1).description
        let results = try await withThrowingTaskGroup(of: [String].self) { group -> [[String]] in
            for _ in 0..<4 {
                group.addTask {
                    var out: [String] = []
                    for _ in 0..<200 {
                        out.append(try Pauli.applyH(try Pauli.tableauIdentity(3), 1).description)
                    }
                    return out
                }
            }
            var all: [[String]] = []
            for try await r in group { all.append(r) }
            return all
        }
        XCTAssertEqual(results.count, 4)
        for r in results {
            XCTAssertEqual(r.count, 200)
            XCTAssertTrue(r.allSatisfy { $0 == expected })
        }
    }
}
