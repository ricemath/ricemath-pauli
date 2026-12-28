import XCTest

@testable import RiceMathPauli

/// Replays the data files of the Java replay test. The values are exact text: no tolerance is needed.
/// The library has no real-number function, so there is no `float` form and no `double` form.
final class ReplayTests: XCTestCase {
    private func gate(_ text: String) throws -> Gate {
        let w = text.split(separator: " ").map(String.init)
        let kinds: [String: Int32] = [
            "H": Pauli.gateH, "S": Pauli.gateS, "SDG": Pauli.gateSDag, "X": Pauli.gateX, "Y": Pauli.gateY,
            "Z": Pauli.gateZ, "CX": Pauli.gateCX, "CZ": Pauli.gateCZ, "SWAP": Pauli.gateSwap,
        ]
        let kind = try XCTUnwrap(kinds[w[0]], text)
        return Gate(kind: kind, a: Int(w[1])!, b: w.count > 2 ? Int(w[2])! : 0)
    }

    private func qubits(_ q: [Int]) -> String { q.isEmpty ? "-" : q.map(String.init).joined(separator: ",") }

    private func check(_ file: String, _ table: Table, _ f: ([String]) throws -> String) -> Int {
        var failed: [String] = []
        for r in table.rows {
            let got: String
            do { got = try f(r) } catch is PauliError { got = "ERROR" } catch { got = "CRASH \(error)" }
            if got != table.get(r, "o") { failed.append("\(file) \(r.joined(separator: " | ")) => \(got)") }
        }
        XCTAssertTrue(failed.isEmpty, "failed rows: \(failed.count) of \(table.rows.count)\n\(failed.prefix(20).joined(separator: "\n"))")
        XCTAssertFalse(table.rows.isEmpty, "no rows in \(file)")
        return table.rows.count
    }

    func testReplay() throws {
        var rows = 0
        let gates = try readTable("gates.tsv")
        rows += check("gates", gates) { r in
            let t = try tableau(gates.get(r, "tableau"))
            let g = try gate(gates.get(r, "gate"))
            let viaGate = try Pauli.applyGate(t, g)
            XCTAssertEqual(viaGate, try Pauli.applyCircuit(t, [g]), "gate and circuit differ")
            return viaGate.description
        }
        let paulis = try readTable("paulis.tsv")
        rows += check("paulis", paulis) { r in
            let a = try pauli(paulis.get(r, "a"))
            let b = paulis.get(r, "b")
            switch paulis.get(r, "function") {
            case "product": return try Pauli.product(a, pauli(b)).description
            case "commutes": return String(try Pauli.commutes(a, pauli(b)))
            case "symplectic_inner_product": return String(try Pauli.symplecticInnerProduct(a, pauli(b)))
            case "support": return qubits(try Pauli.support(a))
            case "weight": return String(try Pauli.weight(a))
            default: throw NSError(domain: "replay", code: 1)
            }
        }
        let ops = try readTable("ops.tsv")
        rows += check("ops", ops) { r in
            let a = try tableau(ops.get(r, "a"))
            switch ops.get(r, "function") {
            case "conjugate": return try Pauli.conjugate(a, pauli(ops.get(r, "b"))).description
            case "compose": return try Pauli.compose(a, tableau(ops.get(r, "b"))).description
            case "inverse": return try Pauli.inverse(a).description
            default: throw NSError(domain: "replay", code: 1)
            }
        }
        let sizes = try readTable("sizes.tsv")
        rows += check("sizes", sizes) { r in
            let n = Int(sizes.get(r, "n"))!
            switch sizes.get(r, "function") {
            case "words": return String(try Pauli.words(n))
            case "tableau_bits_len": return String(try Pauli.tableauBitsLen(n))
            case "tableau_signs_len": return String(try Pauli.tableauSignsLen(n))
            case "synthesis_bound": return String(try Pauli.synthesisBound(n))
            default: throw NSError(domain: "replay", code: 1)
            }
        }
        let text = try readTable("text.tsv")
        rows += check("text", text) { r in
            let input = text.get(r, "input")
            switch text.get(r, "function") {
            case "parse_pauli": return try Pauli.parsePauli(input).description
            case "parse_tableau": return try Pauli.parseTableau(input).description
            default: throw NSError(domain: "replay", code: 1)
            }
        }
        print("replay: \(rows) rows agree with the data files")
        // The data files have no rows for these functions. They are tested in StateTests and
        // ErrorTests instead; this is not a failure.
        let replayed: Set<String> = [
            "apply_gate", "apply_circuit", "product", "commutes", "symplectic_inner_product", "support",
            "weight", "conjugate", "compose", "inverse", "words", "tableau_bits_len", "tableau_signs_len",
            "synthesis_bound", "parse_pauli", "parse_tableau", "write_pauli", "write_tableau",
        ]
        let header = try String(
            contentsOf: repositoryRoot.appendingPathComponent("capi/include/ricemath_pauli.h"), encoding: .utf8)
        let names = header.split(separator: "\n").compactMap { line -> String? in
            guard let r = line.range(of: "rm_pauli_"), line.hasPrefix("int32_t") || line.hasPrefix("const char") else { return nil }
            return String(line[r.upperBound...].prefix { $0 != "(" })
        }
        let none = names.filter { !replayed.contains($0) }
        print("no replay data (the data files do not cover these functions; other tests do): \(none.joined(separator: ", "))")
    }
}
