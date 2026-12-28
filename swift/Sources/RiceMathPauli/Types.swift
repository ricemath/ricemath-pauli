import CRiceMathPauli

/// The kind of an error that the library reports.
public enum PauliErrorKind: Int32, Sendable, Hashable, CaseIterable {
    case invalidInput = 1
    case sizeMismatch = 2
    case notSymplectic = 3
    case parse = 4
    case bufferTooSmall = 5
    case nullPointer = 6
    case panic = 7
    case unknownError = 8

    init(code: Int32) {
        self = PauliErrorKind(rawValue: code & 255) ?? .unknownError
    }
}

/// The error that a function throws when the library rejects an input.
public struct PauliError: Error, Sendable, CustomStringConvertible {
    public let kind: PauliErrorKind
    /// The position of the argument that caused the error, or -1 when the error names no argument.
    public let argumentPosition: Int
    public let field: String
    public let reason: String
    public let expected: UInt64?
    public let found: UInt64?
    public let index: UInt64?
    public let expectedValue: Double?
    public let foundValue: Double?

    public var description: String {
        let name = String(describing: kind)
        return name + (field.isEmpty ? "" : " in " + field) + (reason.isEmpty ? "" : ": " + reason)
    }
}

/// A Pauli string: one letter for each qubit, and a phase.
public struct PauliString: Sendable, Hashable, CustomStringConvertible {
    public var n: Int
    public var x: [UInt64]
    public var z: [UInt64]
    public var phase: UInt32

    public init(n: Int, x: [UInt64], z: [UInt64], phase: UInt32) {
        self.n = n
        self.x = x
        self.z = z
        self.phase = phase
    }

    public var description: String { (try? Pauli.writePauli(self)) ?? "invalid" }
}

/// A Clifford tableau (or the tableau of a stabilizer state).
public struct Tableau: Sendable, Hashable, CustomStringConvertible {
    public var n: Int
    public var bits: [UInt64]
    public var signs: [UInt64]

    public init(n: Int, bits: [UInt64], signs: [UInt64]) {
        self.n = n
        self.bits = bits
        self.signs = signs
    }

    public var description: String { (try? Pauli.writeTableau(self)) ?? "invalid" }
}

/// One gate of a circuit. `kind` is one of the `Pauli.gate...` constants.
public struct Gate: Sendable, Hashable {
    public var kind: Int32
    public var a: Int
    public var b: Int

    public init(kind: Int32, a: Int, b: Int = 0) {
        self.kind = kind
        self.a = a
        self.b = b
    }
}

/// The result of a measurement or a reset.
public struct Measurement: Sendable, Hashable {
    public var outcome: Bool
    public var random: Bool
    public var state: Tableau
}

/// A circuit that maps a Pauli string to a single `Z`, and the qubit of that `Z`.
public struct ZCircuit: Sendable, Hashable {
    public var gates: [Gate]
    public var target: Int
}

/// The canonical rows and signs of a stabilizer state.
public struct CanonicalForm: Sendable, Hashable {
    public var rows: [UInt64]
    public var signs: [UInt64]
}
