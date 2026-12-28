import Foundation
import XCTest

/// Every function of the C header has a call in the wrapper or a line in not-in-this-package.tsv.
final class CoverageTests: XCTestCase {
    func headerNames() throws -> [String] {
        let url = repositoryRoot.appendingPathComponent("capi/include/ricemath_pauli.h")
        let header = try String(contentsOf: url, encoding: .utf8)
        let pattern = try NSRegularExpression(
            pattern: #"^[A-Za-z_][A-Za-z0-9_ ]*?[ *]rm_pauli_(\w+)\("#, options: [.anchorsMatchLines])
        let all = NSRange(header.startIndex..., in: header)
        return pattern.matches(in: header, range: all).compactMap { m in
            Range(m.range(at: 1), in: header).map { String(header[$0]) }
        }
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "no function found in the C header")
        let sources = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathPauli")
        var wrapper = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: sources.path) where file.hasSuffix(".swift") {
            wrapper += try String(contentsOf: sources.appendingPathComponent(file), encoding: .utf8)
        }
        let tsv = try String(
            contentsOf: repositoryRoot.appendingPathComponent("swift/not-in-this-package.tsv"), encoding: .utf8)
        var reasons: [String: String] = [:]
        for line in tsv.split(separator: "\n") {
            let cells = line.split(separator: "\t", maxSplits: 1).map(String.init)
            if cells.count == 2, !cells[1].isEmpty { reasons[cells[0]] = cells[1] }
        }
        var missing: [String] = []
        for name in names {
            let call = try NSRegularExpression(pattern: "\\brm_pauli_\(name)\\b")
            let hit = call.firstMatch(in: wrapper, range: NSRange(wrapper.startIndex..., in: wrapper)) != nil
            if !hit && reasons[name] == nil { missing.append(name) }
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in swift/not-in-this-package.tsv: \(missing)")
        for name in reasons.keys {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name), which is not in the header")
        }
        print("coverage: \(names.count) header functions, \(reasons.count) with a reason")
    }
}
