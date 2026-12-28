import Foundation
import XCTest

@testable import RiceMathPauli

/// The root of the repository, found from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// One table of a data file: a header line and rows split at tabs.
struct Table {
    let columns: [String]
    let rows: [[String]]

    func get(_ row: [String], _ column: String) -> String {
        guard let i = columns.firstIndex(of: column), i < row.count else { return "" }
        return row[i]
    }
}

func readTable(_ name: String) throws -> Table {
    let url = repositoryRoot.appendingPathComponent("tests/fixtures").appendingPathComponent(name)
    let text = try String(contentsOf: url, encoding: .utf8)
    let lines = text.split(separator: "\n", omittingEmptySubsequences: true)
        .filter { !$0.hasPrefix("#") }
    XCTAssertFalse(lines.isEmpty, "no data in \(name)")
    let columns = lines[0].split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
    let rows = lines.dropFirst().map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
    return Table(columns: columns, rows: rows)
}

func tableau(_ text: String) throws -> Tableau { try Pauli.parseTableau(text) }
func pauli(_ text: String) throws -> PauliString { try Pauli.parsePauli(text) }
