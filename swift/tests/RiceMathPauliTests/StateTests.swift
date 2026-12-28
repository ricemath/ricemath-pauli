import XCTest

@testable import RiceMathPauli

/// The functions with no replay data: they have examples and identities here.
final class StateTests: XCTestCase {
    func testBellState() throws {
        let t = try Pauli.stateApplyCircuit(
            try Pauli.zeroState(2), [Gate(kind: Pauli.gateH, a: 0), Gate(kind: Pauli.gateCX, a: 0, b: 1)])
        XCTAssertEqual(try Pauli.expectation(t, try pauli("+XX")), 1)
        let m = try Pauli.measureZ(t, 0, randomBit: false)
        XCTAssertFalse(m.outcome)
        XCTAssertTrue(m.random)
        let m2 = try Pauli.measurePauli(t, try pauli("+ZZ"), randomBit: false)
        XCTAssertFalse(m2.random)
        let r = try Pauli.resetZ(t, 0, randomBit: true)
        XCTAssertEqual(try Pauli.expectation(r.state, try pauli("+ZI")), 1)
        XCTAssertTrue(try Pauli.statesEqual(t, t))
        XCTAssertFalse(try Pauli.statesEqual(t, try Pauli.zeroState(2)))
        let canonical = try Pauli.stabilizerCanonicalForm(t)
        XCTAssertEqual(canonical.rows.count, try Pauli.canonicalRowsLen(2))
        XCTAssertEqual(try Pauli.stateApplyGate(try Pauli.zeroState(1), Gate(kind: Pauli.gateX, a: 0)),
                       try Pauli.stateApplyCircuit(try Pauli.zeroState(1), [Gate(kind: Pauli.gateX, a: 0)]))
        XCTAssertGreaterThan(try Pauli.stateWorkLen(2), 0)
    }

    func testSingleAndTwoQubitGates() throws {
        let id = try Pauli.tableauIdentity(2)
        XCTAssertEqual(try Pauli.applySDag(try Pauli.applyS(id, 0), 0), id)
        XCTAssertEqual(try Pauli.applySqrtXDag(try Pauli.applySqrtX(id, 1), 1), id)
        XCTAssertEqual(try Pauli.applySqrtYDag(try Pauli.applySqrtY(id, 0), 0), id)
        XCTAssertEqual(try Pauli.applyX(try Pauli.applyX(id, 0), 0), id)
        XCTAssertEqual(try Pauli.applyY(try Pauli.applyY(id, 0), 0), id)
        XCTAssertEqual(try Pauli.applyZ(try Pauli.applyZ(id, 0), 0), id)
        XCTAssertEqual(try Pauli.applyH(try Pauli.applyH(id, 0), 0), id)
        XCTAssertEqual(try Pauli.applyCx(try Pauli.applyCx(id, 0, 1), 0, 1), id)
        XCTAssertEqual(try Pauli.applyCy(try Pauli.applyCy(id, 0, 1), 0, 1), id)
        XCTAssertEqual(try Pauli.applyCz(try Pauli.applyCz(id, 0, 1), 0, 1), id)
        XCTAssertEqual(try Pauli.applySwap(try Pauli.applySwap(id, 0, 1), 0, 1), id)
        XCTAssertEqual(try Pauli.applyIswapDag(try Pauli.applyIswap(id, 0, 1), 0, 1), id)
        XCTAssertEqual(try Pauli.applySqrtXxDag(try Pauli.applySqrtXx(id, 0, 1), 0, 1), id)
        XCTAssertEqual(try Pauli.applySqrtYyDag(try Pauli.applySqrtYy(id, 0, 1), 0, 1), id)
        XCTAssertEqual(try Pauli.applySqrtZzDag(try Pauli.applySqrtZz(id, 0, 1), 0, 1), id)
    }

    func testStringsAndText() throws {
        let p = try Pauli.setLetter(try Pauli.identity(3), 1, Pauli.letterY)
        XCTAssertEqual(try Pauli.letter(p, 1), Pauli.letterY)
        XCTAssertEqual(try Pauli.writePauli(p), "+IYI")
        XCTAssertEqual(try Pauli.parsePauli(try Pauli.writePauliReversed(p)).n, 3)
        XCTAssertEqual(try Pauli.parsePauliReversed(try Pauli.writePauliReversed(p)), p)
        XCTAssertEqual(try Pauli.parsePauliSparse(try Pauli.writePauliSparse(p), 3), p)
        let t = try Pauli.applyH(try Pauli.tableauIdentity(2), 0)
        XCTAssertEqual(try Pauli.tableauRow(t, 0).n, 2)
        XCTAssertTrue(try Pauli.isSymplectic(2, t.bits))
        XCTAssertEqual(try Pauli.parseTableau(try Pauli.writeTableau(t)), t)
    }

    func testCircuits() throws {
        let circuit = [
            Gate(kind: Pauli.gateH, a: 0), Gate(kind: Pauli.gateCX, a: 0, b: 1), Gate(kind: Pauli.gateS, a: 1),
        ]
        let t = try Pauli.applyCircuit(try Pauli.tableauIdentity(2), circuit)
        let inverse = try Pauli.invertCircuit(2, circuit)
        XCTAssertEqual(try Pauli.applyCircuit(t, inverse), try Pauli.tableauIdentity(2))
        let doubled = circuit + inverse
        XCTAssertEqual(try Pauli.cancelInversePairs(2, doubled), [])
        let p = try pauli("+XZ")
        let forward = try Pauli.propagatePauli(circuit, p)
        XCTAssertEqual(try Pauli.propagatePauliBack(circuit, forward), p)
        let synthesized = try Pauli.synthesize(t)
        XCTAssertEqual(try Pauli.applyCircuit(try Pauli.tableauIdentity(2), synthesized), t)
        XCTAssertEqual(try Pauli.conjugateInverse(t, try Pauli.conjugate(t, p)), p)
        let z = try Pauli.pauliToZCircuit(try pauli("+XY"))
        XCTAssertFalse(z.gates.isEmpty)
        XCTAssertGreaterThanOrEqual(z.target, 0)
        XCTAssertGreaterThan(try Pauli.pauliToZBound(2), 0)
    }
}
