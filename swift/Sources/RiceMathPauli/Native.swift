import CRiceMathPauli

typealias Detail = UnsafeMutablePointer<rm_pauli_error_detail>?

func wordCount(_ n: Int) -> Int { (max(n, 0) + 63) / 64 }

/// A count of qubits that is safe for sizing storage: the C library does the real range check.
func safeN(_ n: Int) -> Int { min(max(n, 1), 16384) }

private func text(_ tuple: UnsafeRawPointer, _ size: Int) -> String {
    let bytes = UnsafeBufferPointer(start: tuple.assumingMemoryBound(to: UInt8.self), count: size)
    let end = bytes.firstIndex(of: 0) ?? size
    return String(decoding: bytes[0..<end], as: UTF8.self)
}

func makeError(_ code: Int32, _ d: rm_pauli_error_detail) -> PauliError {
    var d = d
    let field = withUnsafeBytes(of: &d.field) { text($0.baseAddress!, 32) }
    let reason = withUnsafeBytes(of: &d.reason) { text($0.baseAddress!, 128) }
    let set = d.set
    return PauliError(
        kind: PauliErrorKind(code: code), argumentPosition: Int(code >> 8) - 1, field: field,
        reason: reason, expected: set & 1 != 0 ? d.expected : nil,
        found: set & 2 != 0 ? d.found : nil, index: set & 4 != 0 ? d.index : nil,
        expectedValue: set & 8 != 0 ? d.expected_value : nil,
        foundValue: set & 16 != 0 ? d.found_value : nil)
}

/// Runs one C call with its own detail storage and throws when the code is not 0.
func call(_ body: (Detail) -> Int32) throws {
    var d = rm_pauli_error_detail()
    let code = withUnsafeMutablePointer(to: &d) { body($0) }
    if code != 0 { throw makeError(code, d) }
}

private func words(_ source: [UInt64], capacity: Int) -> UnsafeMutablePointer<UInt64> {
    let cap = max(1, max(capacity, source.count))
    let p = UnsafeMutablePointer<UInt64>.allocate(capacity: cap)
    p.initialize(repeating: 0, count: cap)
    for (i, w) in source.enumerated() { p[i] = w }
    return p
}

private func read(_ p: UnsafeMutablePointer<UInt64>?, _ count: Int) -> [UInt64] {
    guard let p else { return [] }
    return (0..<max(count, 0)).map { p[$0] }
}

/// A Pauli string in memory that the C library can write.
final class StrBuf {
    var raw: rm_pauli_string

    init(n: Int, x: [UInt64] = [], z: [UInt64] = [], phase: UInt32 = 0, capacity: Int = 0) {
        let cap = max(capacity, wordCount(safeN(n)))
        raw = rm_pauli_string(
            n: n, x: words(x, capacity: cap), z: words(z, capacity: cap), phase: phase)
    }

    convenience init(_ p: PauliString) {
        self.init(n: p.n, x: p.x, z: p.z, phase: p.phase)
    }

    deinit {
        raw.x.deallocate()
        raw.z.deallocate()
    }

    func value() -> PauliString {
        let w = wordCount(raw.n)
        return PauliString(n: raw.n, x: read(raw.x, w), z: read(raw.z, w), phase: raw.phase)
    }
}

/// A tableau in memory that the C library can write.
final class TabBuf {
    var raw: rm_pauli_tableau

    init(n: Int, bits: [UInt64] = [], signs: [UInt64] = [], bitsLen: Int? = nil, signsLen: Int? = nil) {
        let m = safeN(n)
        raw = rm_pauli_tableau(
            n: n, bits: words(bits, capacity: bitsLen ?? 4 * m * wordCount(m)),
            signs: words(signs, capacity: signsLen ?? wordCount(2 * m)))
    }

    convenience init(_ t: Tableau) {
        self.init(n: t.n, bits: t.bits, signs: t.signs)
    }

    deinit {
        raw.bits.deallocate()
        raw.signs.deallocate()
    }

    func value() -> Tableau {
        let n = raw.n
        return Tableau(
            n: n, bits: read(raw.bits, 4 * n * wordCount(n)), signs: read(raw.signs, wordCount(2 * n)))
    }
}

func cGates(_ gates: [Gate], capacity: Int = 1) -> [rm_pauli_gate] {
    var out = gates.map { rm_pauli_gate(kind: $0.kind, a: $0.a, b: $0.b) }
    while out.count < max(1, capacity) { out.append(rm_pauli_gate(kind: 0, a: 0, b: 0)) }
    return out
}

func swiftGates(_ gates: [rm_pauli_gate], _ count: Int) -> [Gate] {
    gates.prefix(max(count, 0)).map { Gate(kind: $0.kind, a: $0.a, b: $0.b) }
}

/// The random source that a C callback calls.
final class RngBox {
    let next: () -> UInt64
    init(_ next: @escaping () -> UInt64) { self.next = next }
}

let rngCallback: @convention(c) (UnsafeMutableRawPointer?) -> UInt64 = { context in
    Unmanaged<RngBox>.fromOpaque(context!).takeUnretainedValue().next()
}

func withRng<T>(_ source: () -> UInt64, _ body: (UnsafeMutableRawPointer) throws -> T) throws -> T {
    try withoutActuallyEscaping(source) { escaping in
        let box = RngBox(escaping)
        return try withExtendedLifetime(box) { try body(Unmanaged.passUnretained(box).toOpaque()) }
    }
}
