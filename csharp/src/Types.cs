using System;

namespace RiceMath.Pauli;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input value is not allowed.</summary>
    InvalidInput = 1,
    /// <summary>Two inputs have different sizes.</summary>
    SizeMismatch = 2,
    /// <summary>A tableau is not symplectic.</summary>
    NotSymplectic = 3,
    /// <summary>A text could not be parsed.</summary>
    Parse = 4,
    /// <summary>An output buffer is too small.</summary>
    BufferTooSmall = 5,
    /// <summary>A required pointer was null.</summary>
    NullPointer = 6,
    /// <summary>The library stopped on an internal fault.</summary>
    Panic = 7,
    /// <summary>The kind is not known to this binding.</summary>
    UnknownError = 8,
}

/// <summary>A letter of a Pauli string.</summary>
public enum PauliLetter
{
    /// <summary>Identity.</summary>
    I = 0,
    /// <summary>Pauli X.</summary>
    X = 1,
    /// <summary>Pauli Y.</summary>
    Y = 2,
    /// <summary>Pauli Z.</summary>
    Z = 3,
}

/// <summary>The kind of a gate of a circuit.</summary>
public enum GateKind
{
    /// <summary>Hadamard.</summary>
    H = 0,
    /// <summary>Phase gate S.</summary>
    S = 1,
    /// <summary>Inverse of S.</summary>
    SDag = 2,
    /// <summary>Pauli X.</summary>
    X = 3,
    /// <summary>Pauli Y.</summary>
    Y = 4,
    /// <summary>Pauli Z.</summary>
    Z = 5,
    /// <summary>Controlled X.</summary>
    CX = 6,
    /// <summary>Controlled Z.</summary>
    CZ = 7,
    /// <summary>Swap.</summary>
    Swap = 8,
}

/// <summary>One gate: its kind and one or two qubits (B is 0 for a one-qubit gate).</summary>
public readonly record struct Gate(GateKind Kind, int A, int B = 0);

/// <summary>A circuit that turns a Pauli string into a single Z, and the qubit that carries the Z.</summary>
public readonly record struct ZCircuit(Gate[] Gates, int Target);

/// <summary>The error of a call of the library. It holds the error kind and the fields of the C error detail.</summary>
public sealed class PauliException : Exception
{
    /// <summary>Make an error from its parts.</summary>
    public PauliException(ErrorKind kind, string message)
        : base(message)
    {
        Kind = kind;
        Field = string.Empty;
        Reason = string.Empty;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The position (from 0) of the faulty argument, or null when the library names none.</summary>
    public int? ArgumentPosition { get; init; }

    /// <summary>The name of the faulty field or argument.</summary>
    public string Field { get; init; }

    /// <summary>The reason in the words of the library.</summary>
    public string Reason { get; init; }

    /// <summary>The expected size or count, when the library gives it.</summary>
    public ulong? Expected { get; init; }

    /// <summary>The size or count found, when the library gives it.</summary>
    public ulong? Found { get; init; }

    /// <summary>The index of the fault, when the library gives it.</summary>
    public ulong? Index { get; init; }

    /// <summary>The expected number, when the library gives it.</summary>
    public double? ExpectedValue { get; init; }

    /// <summary>The number found, when the library gives it.</summary>
    public double? FoundValue { get; init; }
}

/// <summary>A Pauli string on N qubits: the X words, the Z words and a phase (the power of i, 0 to 3).</summary>
public sealed class PauliString
{
    /// <summary>Make a string from its parts. The caller keeps no other use of the arrays.</summary>
    public PauliString(int n, ulong[] x, ulong[] z, uint phase)
    {
        N = n;
        X = x;
        Z = z;
        Phase = phase;
    }

    /// <summary>The number of qubits.</summary>
    public int N { get; internal set; }

    /// <summary>The X words. Qubit q is bit q % 64 of word q / 64.</summary>
    public ulong[] X { get; }

    /// <summary>The Z words.</summary>
    public ulong[] Z { get; }

    /// <summary>The phase as a power of i (0 to 3).</summary>
    public uint Phase { get; internal set; }

    /// <summary>The text form, for example +XIZ.</summary>
    public override string ToString() => PauliLibrary.WritePauli(this);
}

/// <summary>A Clifford tableau on N qubits: the bit words and the sign words.</summary>
public sealed class Tableau
{
    /// <summary>Make a tableau from its parts. The caller keeps no other use of the arrays.</summary>
    public Tableau(int n, ulong[] bits, ulong[] signs)
    {
        N = n;
        Bits = bits;
        Signs = signs;
    }

    /// <summary>The number of qubits.</summary>
    public int N { get; internal set; }

    /// <summary>The bit words of the 2N rows.</summary>
    public ulong[] Bits { get; }

    /// <summary>The sign words.</summary>
    public ulong[] Signs { get; }

    /// <summary>The text form: 2N Pauli texts separated by commas.</summary>
    public override string ToString() => PauliLibrary.WriteTableau(this);
}

/// <summary>The result of a measurement of a stabilizer state.</summary>
/// <param name="Outcome">True when the outcome is the eigenvalue -1.</param>
/// <param name="Random">True when the outcome was random (probability 1/2).</param>
public readonly record struct Measurement(bool Outcome, bool Random);
