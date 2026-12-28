import CRiceMathPauli

/// The functions of the library. Each function throws `PauliError` when the library rejects an input.
public enum Pauli {
    public static let letterI: Int32 = 0
    public static let letterX: Int32 = 1
    public static let letterY: Int32 = 2
    public static let letterZ: Int32 = 3
    public static let gateH: Int32 = 0
    public static let gateS: Int32 = 1
    public static let gateSDag: Int32 = 2
    public static let gateX: Int32 = 3
    public static let gateY: Int32 = 4
    public static let gateZ: Int32 = 5
    public static let gateCX: Int32 = 6
    public static let gateCZ: Int32 = 7
    public static let gateSwap: Int32 = 8
    public static let maxQubits = 16384

    // MARK: sizes

    private typealias SizeFn = (Int, UnsafeMutablePointer<Int>?, Detail) -> Int32

    private static func size(_ f: SizeFn, _ n: Int) throws -> Int {
        var out = 0
        try call { f(n, &out, $0) }
        return out
    }

    public static func words(_ n: Int) throws -> Int { try size(rm_pauli_words, n) }
    public static func tableauBitsLen(_ n: Int) throws -> Int { try size(rm_pauli_tableau_bits_len, n) }
    public static func tableauSignsLen(_ n: Int) throws -> Int { try size(rm_pauli_tableau_signs_len, n) }
    public static func synthesisBound(_ n: Int) throws -> Int { try size(rm_pauli_synthesis_bound, n) }
    public static func pauliToZBound(_ n: Int) throws -> Int { try size(rm_pauli_pauli_to_z_bound, n) }
    public static func stateWorkLen(_ n: Int) throws -> Int { try size(rm_pauli_state_work_len, n) }
    public static func canonicalRowsLen(_ n: Int) throws -> Int { try size(rm_pauli_canonical_rows_len, n) }

    // MARK: Pauli strings

    public static func identity(_ n: Int) throws -> PauliString {
        let s = StrBuf(n: n)
        s.raw.n = n
        try call { rm_pauli_identity(&s.raw, $0) }
        return s.value()
    }

    public static func letter(_ p: PauliString, _ q: Int) throws -> Int32 {
        let s = StrBuf(p)
        var out: Int32 = 0
        try call { rm_pauli_letter(&s.raw, q, &out, $0) }
        return out
    }

    public static func setLetter(_ p: PauliString, _ q: Int, _ letter: Int32) throws -> PauliString {
        let s = StrBuf(p)
        try call { rm_pauli_set_letter(&s.raw, q, letter, $0) }
        return s.value()
    }

    public static func weight(_ p: PauliString) throws -> Int {
        let s = StrBuf(p)
        var out = 0
        try call { rm_pauli_weight(&s.raw, &out, $0) }
        return out
    }

    public static func support(_ p: PauliString) throws -> [Int] {
        let s = StrBuf(p)
        var out = [Int](repeating: 0, count: max(1, p.n))
        var count = 0
        let length = out.count
        try call { rm_pauli_support(&s.raw, &out, length, &count, $0) }
        return Array(out.prefix(count))
    }

    public static func product(_ a: PauliString, _ b: PauliString) throws -> PauliString {
        let x = StrBuf(a), y = StrBuf(b), out = StrBuf(n: a.n)
        try call { rm_pauli_product(&x.raw, &y.raw, &out.raw, $0) }
        return out.value()
    }

    public static func symplecticInnerProduct(_ a: PauliString, _ b: PauliString) throws -> UInt8 {
        let x = StrBuf(a), y = StrBuf(b)
        var out: UInt8 = 0
        try call { rm_pauli_symplectic_inner_product(&x.raw, &y.raw, &out, $0) }
        return out
    }

    public static func commutes(_ a: PauliString, _ b: PauliString) throws -> Bool {
        let x = StrBuf(a), y = StrBuf(b)
        var out: Int32 = 0
        try call { rm_pauli_commutes(&x.raw, &y.raw, &out, $0) }
        return out != 0
    }

    // MARK: gates

    private typealias OneFn = (UnsafeMutablePointer<rm_pauli_tableau>?, Int, Detail) -> Int32
    private typealias TwoFn = (UnsafeMutablePointer<rm_pauli_tableau>?, Int, Int, Detail) -> Int32

    private static func one(_ f: OneFn, _ t: Tableau, _ q: Int) throws -> Tableau {
        let s = TabBuf(t)
        try call { f(&s.raw, q, $0) }
        return s.value()
    }

    private static func two(_ f: TwoFn, _ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        let s = TabBuf(t)
        try call { f(&s.raw, a, b, $0) }
        return s.value()
    }

    public static func applyH(_ t: Tableau, _ q: Int) throws -> Tableau { try one(rm_pauli_apply_h, t, q) }
    public static func applyS(_ t: Tableau, _ q: Int) throws -> Tableau { try one(rm_pauli_apply_s, t, q) }
    public static func applySDag(_ t: Tableau, _ q: Int) throws -> Tableau { try one(rm_pauli_apply_s_dag, t, q) }
    public static func applyX(_ t: Tableau, _ q: Int) throws -> Tableau { try one(rm_pauli_apply_x, t, q) }
    public static func applyY(_ t: Tableau, _ q: Int) throws -> Tableau { try one(rm_pauli_apply_y, t, q) }
    public static func applyZ(_ t: Tableau, _ q: Int) throws -> Tableau { try one(rm_pauli_apply_z, t, q) }
    public static func applySqrtX(_ t: Tableau, _ q: Int) throws -> Tableau { try one(rm_pauli_apply_sqrt_x, t, q) }
    public static func applySqrtXDag(_ t: Tableau, _ q: Int) throws -> Tableau {
        try one(rm_pauli_apply_sqrt_x_dag, t, q)
    }
    public static func applySqrtY(_ t: Tableau, _ q: Int) throws -> Tableau { try one(rm_pauli_apply_sqrt_y, t, q) }
    public static func applySqrtYDag(_ t: Tableau, _ q: Int) throws -> Tableau {
        try one(rm_pauli_apply_sqrt_y_dag, t, q)
    }

    public static func applyCx(_ t: Tableau, _ control: Int, _ target: Int) throws -> Tableau {
        try two(rm_pauli_apply_cx, t, control, target)
    }
    public static func applyCy(_ t: Tableau, _ control: Int, _ target: Int) throws -> Tableau {
        try two(rm_pauli_apply_cy, t, control, target)
    }
    public static func applyCz(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_cz, t, a, b)
    }
    public static func applySwap(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_swap, t, a, b)
    }
    public static func applyIswap(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_iswap, t, a, b)
    }
    public static func applyIswapDag(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_iswap_dag, t, a, b)
    }
    public static func applySqrtXx(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_sqrt_xx, t, a, b)
    }
    public static func applySqrtXxDag(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_sqrt_xx_dag, t, a, b)
    }
    public static func applySqrtYy(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_sqrt_yy, t, a, b)
    }
    public static func applySqrtYyDag(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_sqrt_yy_dag, t, a, b)
    }
    public static func applySqrtZz(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_sqrt_zz, t, a, b)
    }
    public static func applySqrtZzDag(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau {
        try two(rm_pauli_apply_sqrt_zz_dag, t, a, b)
    }

    // MARK: tableau and circuit

    public static func tableauIdentity(_ n: Int) throws -> Tableau {
        let s = TabBuf(n: n)
        try call { rm_pauli_tableau_identity(&s.raw, $0) }
        return s.value()
    }

    public static func isSymplectic(_ n: Int, _ bits: [UInt64]) throws -> Bool {
        var b = bits
        if b.isEmpty { b = [0] }
        var out: Int32 = 0
        let length = bits.count
        try call { rm_pauli_is_symplectic(n, &b, length, &out, $0) }
        return out != 0
    }

    public static func tableauRow(_ t: Tableau, _ r: Int) throws -> PauliString {
        let s = TabBuf(t), out = StrBuf(n: t.n)
        try call { rm_pauli_tableau_row(&s.raw, r, &out.raw, $0) }
        return out.value()
    }

    public static func applyGate(_ t: Tableau, _ gate: Gate) throws -> Tableau {
        let s = TabBuf(t)
        var g = cGates([gate])
        try call { rm_pauli_apply_gate(&s.raw, &g, $0) }
        return s.value()
    }

    public static func applyCircuit(_ t: Tableau, _ gates: [Gate]) throws -> Tableau {
        let s = TabBuf(t)
        var g = cGates(gates)
        let count = gates.count
        try call { rm_pauli_apply_circuit(&s.raw, &g, count, $0) }
        return s.value()
    }

    // MARK: compose, inverse, random, synthesis

    public static func conjugate(_ t: Tableau, _ p: PauliString) throws -> PauliString {
        let a = TabBuf(t), b = StrBuf(p), out = StrBuf(n: p.n)
        try call { rm_pauli_conjugate(&a.raw, &b.raw, &out.raw, $0) }
        return out.value()
    }

    public static func conjugateInverse(_ t: Tableau, _ p: PauliString) throws -> PauliString {
        let a = TabBuf(t), b = StrBuf(p), out = StrBuf(n: p.n)
        var work = [UInt64](repeating: 0, count: max(1, 2 * wordCount(p.n)))
        let length = 2 * wordCount(p.n)
        try call { rm_pauli_conjugate_inverse(&a.raw, &b.raw, &out.raw, &work, length, $0) }
        return out.value()
    }

    public static func compose(_ first: Tableau, _ second: Tableau) throws -> Tableau {
        let a = TabBuf(first), b = TabBuf(second), out = TabBuf(n: first.n)
        try call { rm_pauli_compose(&a.raw, &b.raw, &out.raw, $0) }
        return out.value()
    }

    public static func inverse(_ t: Tableau) throws -> Tableau {
        let a = TabBuf(t), out = TabBuf(n: t.n)
        try call { rm_pauli_inverse(&a.raw, &out.raw, $0) }
        return out.value()
    }

    public static func randomClifford(_ n: Int, source: () -> UInt64) throws -> Tableau {
        let out = TabBuf(n: n)
        try withRng(source) { context in
            try call { rm_pauli_random_clifford(&out.raw, rngCallback, context, $0) }
        }
        return out.value()
    }

    public static func randomPauli(_ n: Int, source: () -> UInt64) throws -> PauliString {
        let out = StrBuf(n: n)
        try withRng(source) { context in
            try call { rm_pauli_random_pauli(&out.raw, rngCallback, context, $0) }
        }
        return out.value()
    }

    public static func randomPauliNonidentity(_ n: Int, source: () -> UInt64) throws -> PauliString {
        let out = StrBuf(n: n)
        try withRng(source) { context in
            try call { rm_pauli_random_pauli_nonidentity(&out.raw, rngCallback, context, $0) }
        }
        return out.value()
    }

    public static func synthesize(_ t: Tableau) throws -> [Gate] {
        let bound = try synthesisBound(t.n)
        let a = TabBuf(t), work = TabBuf(n: t.n)
        var g = cGates([], capacity: bound)
        var count = 0
        try call { rm_pauli_synthesize(&a.raw, &work.raw, &g, bound, &count, $0) }
        return swiftGates(g, count)
    }

    // MARK: text

    private static func parse(_ s: String, sparseN: Int?, reversed: Bool) throws -> PauliString {
        let length = s.utf8.count
        let capacity = max(1, wordCount(sparseN ?? length))
        let out = StrBuf(n: 0, capacity: capacity)
        try s.withCString { text in
            try call { detail in
                if let n = sparseN {
                    return rm_pauli_parse_pauli_sparse(text, length, n, &out.raw, capacity, detail)
                }
                if reversed {
                    return rm_pauli_parse_pauli_reversed(text, length, &out.raw, capacity, detail)
                }
                return rm_pauli_parse_pauli(text, length, &out.raw, capacity, detail)
            }
        }
        return out.value()
    }

    public static func parsePauli(_ s: String) throws -> PauliString {
        try parse(s, sparseN: nil, reversed: false)
    }
    public static func parsePauliSparse(_ s: String, _ n: Int) throws -> PauliString {
        try parse(s, sparseN: n, reversed: false)
    }
    public static func parsePauliReversed(_ s: String) throws -> PauliString {
        try parse(s, sparseN: nil, reversed: true)
    }

    private typealias WriteStrFn = (
        UnsafePointer<rm_pauli_string>?, UnsafeMutablePointer<CChar>?, Int, UnsafeMutablePointer<Int>?, Detail
    ) -> Int32

    /// Calls a write function with a buffer that doubles while the library says it is too small.
    private static func writeText(
        start: Int, _ body: (UnsafeMutablePointer<CChar>, Int, UnsafeMutablePointer<Int>, Detail) -> Int32
    ) throws -> String {
        var capacity = max(16, start)
        while true {
            var buffer = [CChar](repeating: 0, count: capacity)
            var length = 0
            let size = capacity
            do {
                try call { detail in
                    buffer.withUnsafeMutableBufferPointer { body($0.baseAddress!, size, &length, detail) }
                }
                return buffer.withUnsafeBufferPointer { String(cString: $0.baseAddress!) }
            } catch let e as PauliError {
                if e.kind != .bufferTooSmall || capacity > (1 << 31) { throw e }
                capacity *= 2
            }
        }
    }

    private static func write(_ f: WriteStrFn, _ p: PauliString, start: Int) throws -> String {
        let s = StrBuf(p)
        return try writeText(start: start) { f(&s.raw, $0, $1, $2, $3) }
    }

    public static func writePauli(_ p: PauliString) throws -> String {
        try write(rm_pauli_write_pauli, p, start: p.n + 3)
    }
    public static func writePauliSparse(_ p: PauliString) throws -> String {
        try write(rm_pauli_write_pauli_sparse, p, start: 8 * p.n + 16)
    }
    public static func writePauliReversed(_ p: PauliString) throws -> String {
        try write(rm_pauli_write_pauli_reversed, p, start: p.n + 3)
    }

    public static func parseTableau(_ s: String) throws -> Tableau {
        let commas = s.utf8.filter { $0 == 44 }.count
        let n = min(max(1, (commas + 1) / 2), maxQubits)
        let bitsLen = 4 * n * wordCount(n)
        let signsLen = wordCount(2 * n)
        let length = s.utf8.count
        let out = TabBuf(n: n, bitsLen: bitsLen, signsLen: signsLen)
        try s.withCString { text in
            try call { rm_pauli_parse_tableau(text, length, &out.raw, bitsLen, signsLen, $0) }
        }
        return out.value()
    }

    public static func writeTableau(_ t: Tableau) throws -> String {
        let s = TabBuf(t)
        return try writeText(start: 2 * t.n * (t.n + 2)) { rm_pauli_write_tableau(&s.raw, $0, $1, $2, $3) }
    }

    /// The version text of the C library.
    public static func version() -> String {
        String(cString: rm_pauli_version())
    }

    // MARK: circuits

    public static func invertCircuit(_ n: Int, _ gates: [Gate]) throws -> [Gate] {
        var input = cGates(gates)
        var out = cGates([], capacity: gates.count)
        let count = gates.count
        try call { rm_pauli_invert_circuit(n, &input, count, &out, count, $0) }
        return swiftGates(out, count)
    }

    public static func cancelInversePairs(_ n: Int, _ gates: [Gate]) throws -> [Gate] {
        var g = cGates(gates)
        var count = 0
        let length = gates.count
        try call { rm_pauli_cancel_inverse_pairs(n, &g, length, &count, $0) }
        return swiftGates(g, count)
    }

    private typealias PropagateFn = (
        UnsafePointer<rm_pauli_gate>?, Int, UnsafeMutablePointer<rm_pauli_string>?, Detail
    ) -> Int32

    private static func propagate(_ f: PropagateFn, _ gates: [Gate], _ p: PauliString) throws -> PauliString {
        var g = cGates(gates)
        let s = StrBuf(p)
        let count = gates.count
        try call { f(&g, count, &s.raw, $0) }
        return s.value()
    }

    public static func propagatePauli(_ gates: [Gate], _ p: PauliString) throws -> PauliString {
        try propagate(rm_pauli_propagate_pauli, gates, p)
    }
    public static func propagatePauliBack(_ gates: [Gate], _ p: PauliString) throws -> PauliString {
        try propagate(rm_pauli_propagate_pauli_back, gates, p)
    }

    public static func pauliToZCircuit(_ p: PauliString) throws -> ZCircuit {
        let bound = try pauliToZBound(p.n)
        let s = StrBuf(p)
        var g = cGates([], capacity: bound)
        var count = 0
        var target = 0
        try call { rm_pauli_pauli_to_z_circuit(&s.raw, &g, bound, &count, &target, $0) }
        return ZCircuit(gates: swiftGates(g, count), target: target)
    }

    // MARK: stabilizer states

    public static func zeroState(_ n: Int) throws -> Tableau {
        let s = TabBuf(n: n)
        try call { rm_pauli_zero_state(&s.raw, $0) }
        return s.value()
    }

    public static func stateApplyGate(_ t: Tableau, _ gate: Gate) throws -> Tableau {
        let s = TabBuf(t)
        var g = cGates([gate])
        try call { rm_pauli_state_apply_gate(&s.raw, &g, $0) }
        return s.value()
    }

    public static func stateApplyCircuit(_ t: Tableau, _ gates: [Gate]) throws -> Tableau {
        let s = TabBuf(t)
        var g = cGates(gates)
        let count = gates.count
        try call { rm_pauli_state_apply_circuit(&s.raw, &g, count, $0) }
        return s.value()
    }

    private static func workspace(_ n: Int) throws -> ([UInt64], Int) {
        let length = try stateWorkLen(n)
        return ([UInt64](repeating: 0, count: max(1, length)), length)
    }

    public static func measureZ(_ t: Tableau, _ qubit: Int, randomBit: Bool) throws -> Measurement {
        let s = TabBuf(t)
        var (work, length) = try workspace(t.n)
        var outcome: Int32 = 0, random: Int32 = 0
        try call { rm_pauli_measure_z(&s.raw, qubit, randomBit ? 1 : 0, &work, length, &outcome, &random, $0) }
        return Measurement(outcome: outcome != 0, random: random != 0, state: s.value())
    }

    public static func resetZ(_ t: Tableau, _ qubit: Int, randomBit: Bool) throws -> Measurement {
        let s = TabBuf(t)
        var (work, length) = try workspace(t.n)
        var outcome: Int32 = 0, random: Int32 = 0
        try call { rm_pauli_reset_z(&s.raw, qubit, randomBit ? 1 : 0, &work, length, &outcome, &random, $0) }
        return Measurement(outcome: outcome != 0, random: random != 0, state: s.value())
    }

    public static func measurePauli(_ t: Tableau, _ p: PauliString, randomBit: Bool) throws -> Measurement {
        let s = TabBuf(t), q = StrBuf(p)
        var (work, length) = try workspace(t.n)
        var outcome: Int32 = 0, random: Int32 = 0
        try call {
            rm_pauli_measure_pauli(&s.raw, &q.raw, randomBit ? 1 : 0, &work, length, &outcome, &random, $0)
        }
        return Measurement(outcome: outcome != 0, random: random != 0, state: s.value())
    }

    public static func expectation(_ t: Tableau, _ p: PauliString) throws -> Int32 {
        let s = TabBuf(t), q = StrBuf(p)
        var (work, length) = try workspace(t.n)
        var out: Int32 = 0
        try call { rm_pauli_expectation(&s.raw, &q.raw, &work, length, &out, $0) }
        return out
    }

    public static func stabilizerCanonicalForm(_ t: Tableau) throws -> CanonicalForm {
        let s = TabBuf(t)
        let rowsLen = try canonicalRowsLen(t.n)
        let signsLen = wordCount(t.n)
        var rows = [UInt64](repeating: 0, count: max(1, rowsLen))
        var signs = [UInt64](repeating: 0, count: max(1, signsLen))
        try call { rm_pauli_stabilizer_canonical_form(&s.raw, &rows, rowsLen, &signs, signsLen, $0) }
        return CanonicalForm(rows: Array(rows.prefix(rowsLen)), signs: Array(signs.prefix(signsLen)))
    }

    public static func statesEqual(_ a: Tableau, _ b: Tableau) throws -> Bool {
        let x = TabBuf(a), y = TabBuf(b)
        var (work, length) = try workspace(a.n)
        var out: Int32 = 0
        try call { rm_pauli_states_equal(&x.raw, &y.raw, &work, length, &out, $0) }
        return out != 0
    }
}
