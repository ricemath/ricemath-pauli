import XCTest

@testable import RiceMathPauli

final class ErrorTests: XCTestCase {
    private func kind(_ f: () throws -> Void) -> PauliErrorKind? {
        do { try f() } catch let e as PauliError { return e.kind } catch { return nil }
        return nil
    }

    func testParseError() {
        XCTAssertEqual(kind { _ = try Pauli.parsePauli("QQ") }, .parse)
        XCTAssertEqual(kind { _ = try Pauli.parseTableau("not a tableau") }, .parse)
    }

    func testInvalidInput() {
        XCTAssertEqual(kind { _ = try Pauli.tableauIdentity(0) }, .invalidInput)
        XCTAssertEqual(kind { _ = try Pauli.tableauBitsLen(0) }, .invalidInput)
        XCTAssertEqual(kind { _ = try Pauli.applyH(try Pauli.tableauIdentity(2), 5) }, .invalidInput)
    }

    func testSizeMismatch() throws {
        let a = try pauli("+XX"), b = try pauli("+X")
        XCTAssertEqual(kind { _ = try Pauli.product(a, b) }, .sizeMismatch)
    }

    func testDetailFields() throws {
        do {
            _ = try Pauli.tableauBitsLen(0)
            XCTFail("no error")
        } catch let e as PauliError {
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertFalse(e.description.isEmpty)
            XCTAssertGreaterThanOrEqual(e.argumentPosition, -1)
        }
    }

    func testNoErrorForGoodInput() throws {
        XCTAssertEqual(try Pauli.words(0), 0)
        XCTAssertEqual(try Pauli.words(65), 2)
    }

    func testRandomSource() throws {
        var state: UInt64 = 12345
        let next: () -> UInt64 = {
            state = state &* 6364136223846793005 &+ 1442695040888963407
            return state
        }
        let t = try Pauli.randomClifford(3, source: next)
        XCTAssertTrue(try Pauli.isSymplectic(3, t.bits))
        let p = try Pauli.randomPauliNonidentity(4, source: next)
        XCTAssertGreaterThan(try Pauli.weight(p), 0)
        _ = try Pauli.randomPauli(4, source: next)
    }

    func testVersion() {
        XCTAssertFalse(Pauli.version().isEmpty)
    }
}
