import RiceMathPauli

do {
    var t = try Pauli.tableauIdentity(2)
    t = try Pauli.applyH(t, 0)
    t = try Pauli.applyCx(t, 0, 1)
    let z0 = try Pauli.parsePauli("+ZI")
    print(try Pauli.conjugate(t, z0))
    do {
        _ = try Pauli.parsePauli("QQ")
    } catch let e as PauliError {
        print(e.kind)
    }
} catch {
    print("error: \(error)")
}
