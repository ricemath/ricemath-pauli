package com.ricemath.pauli;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.util.function.LongSupplier;

/**
 * Pauli strings and Clifford tableaux. Each method calls the C library and keeps no memory after the call.
 * The values are immutable: a method that changes a tableau or a string returns a new one.
 */
public final class Pauli {
    /** Letter I. */
    public static final int LETTER_I = 0;
    /** Letter X. */
    public static final int LETTER_X = 1;
    /** Letter Y. */
    public static final int LETTER_Y = 2;
    /** Letter Z. */
    public static final int LETTER_Z = 3;
    /** Gate H. */
    public static final int GATE_H = 0;
    /** Gate S. */
    public static final int GATE_S = 1;
    /** Gate S dagger. */
    public static final int GATE_S_DAG = 2;
    /** Gate X. */
    public static final int GATE_X = 3;
    /** Gate Y. */
    public static final int GATE_Y = 4;
    /** Gate Z. */
    public static final int GATE_Z = 5;
    /** Gate CX. */
    public static final int GATE_CX = 6;
    /** Gate CZ. */
    public static final int GATE_CZ = 7;
    /** Gate SWAP. */
    public static final int GATE_SWAP = 8;
    /** The largest number of qubits. */
    public static final int MAX_QUBITS = 16384;

    private Pauli() {
    }

    private static long size(String fn, long n) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            Native.call(a, fn, "zp", n, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Returns the number of 64-bit words for n qubits.
     *
     * @param n the number of qubits
     * @return the number of words
     */
    public static long words(long n) {
        return size("rm_pauli_words", n);
    }

    /**
     * Returns the length of the bits storage of a tableau.
     *
     * @param n the number of qubits
     * @return the number of words
     */
    public static long tableauBitsLen(long n) {
        return size("rm_pauli_tableau_bits_len", n);
    }

    /**
     * Returns the length of the signs storage of a tableau.
     *
     * @param n the number of qubits
     * @return the number of words
     */
    public static long tableauSignsLen(long n) {
        return size("rm_pauli_tableau_signs_len", n);
    }

    /**
     * Returns the largest number of gates that synthesis can need.
     *
     * @param n the number of qubits
     * @return the bound
     */
    public static long synthesisBound(long n) {
        return size("rm_pauli_synthesis_bound", n);
    }

    /**
     * Returns the largest number of gates of a circuit from a Pauli string to a Z.
     *
     * @param n the number of qubits
     * @return the bound
     */
    public static long pauliToZBound(long n) {
        return size("rm_pauli_pauli_to_z_bound", n);
    }

    /**
     * Returns the identity Pauli string.
     *
     * @param n the number of qubits
     * @return the string
     */
    public static PauliString identity(int n) {
        try (Arena a = Arena.ofConfined()) {
            Native.Str s = Native.Str.empty(a, n);
            Native.call(a, "rm_pauli_identity", "p", s.seg);
            return s.get();
        }
    }

    /**
     * Returns the letter of a qubit.
     *
     * @param p the string
     * @param q the qubit
     * @return one of the {@code LETTER_*} constants
     */
    public static int letter(PauliString p, long q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(4, 4);
            Native.call(a, "rm_pauli_letter", "pzp", Native.Str.of(a, p).seg, q, out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Returns a string with one letter changed.
     *
     * @param p the string
     * @param q the qubit
     * @param letter one of the {@code LETTER_*} constants
     * @return the new string
     */
    public static PauliString setLetter(PauliString p, long q, int letter) {
        try (Arena a = Arena.ofConfined()) {
            Native.Str s = Native.Str.of(a, p);
            Native.call(a, "rm_pauli_set_letter", "pzi", s.seg, q, letter);
            return s.get();
        }
    }

    /**
     * Returns the number of qubits where the string is not I.
     *
     * @param p the string
     * @return the weight
     */
    public static long weight(PauliString p) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            Native.call(a, "rm_pauli_weight", "pp", Native.Str.of(a, p).seg, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Returns the qubits where the string is not I.
     *
     * @param p the string
     * @return the qubits, in order
     */
    public static long[] support(PauliString p) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8L * Math.max(1, p.n()), 8);
            MemorySegment count = a.allocate(8, 8);
            Native.call(a, "rm_pauli_support", "ppzp", Native.Str.of(a, p).seg, out, (long) p.n(), count);
            long[] result = new long[(int) count.get(ValueLayout.JAVA_LONG, 0)];
            MemorySegment.copy(out, ValueLayout.JAVA_LONG, 0, result, 0, result.length);
            return result;
        }
    }

    /**
     * Returns the product of two strings.
     *
     * @param x the first string
     * @param y the second string
     * @return the product
     */
    public static PauliString product(PauliString x, PauliString y) {
        try (Arena a = Arena.ofConfined()) {
            Native.Str out = Native.Str.empty(a, x.n());
            Native.call(a, "rm_pauli_product", "ppp", Native.Str.of(a, x).seg, Native.Str.of(a, y).seg, out.seg);
            return out.get();
        }
    }

    /**
     * Returns the symplectic inner product of two strings.
     *
     * @param x the first string
     * @param y the second string
     * @return 0 or 1
     */
    public static int symplecticInnerProduct(PauliString x, PauliString y) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(1);
            Native.call(a, "rm_pauli_symplectic_inner_product", "ppp", Native.Str.of(a, x).seg,
                    Native.Str.of(a, y).seg, out);
            return out.get(ValueLayout.JAVA_BYTE, 0) & 255;
        }
    }

    /**
     * Tells whether two strings commute.
     *
     * @param x the first string
     * @param y the second string
     * @return true when they commute
     */
    public static boolean commutes(PauliString x, PauliString y) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(4, 4);
            Native.call(a, "rm_pauli_commutes", "ppp", Native.Str.of(a, x).seg, Native.Str.of(a, y).seg, out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    private static Tableau one(String fn, Tableau t, long q) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab s = Native.Tab.of(a, t);
            Native.call(a, fn, "pz", s.seg, q);
            return s.get();
        }
    }

    private static Tableau two(String fn, Tableau t, long x, long y) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab s = Native.Tab.of(a, t);
            Native.call(a, fn, "pzz", s.seg, x, y);
            return s.get();
        }
    }

    /**
     * Applies H.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applyH(Tableau t, long q) {
        return one("rm_pauli_apply_h", t, q);
    }

    /**
     * Applies S.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applyS(Tableau t, long q) {
        return one("rm_pauli_apply_s", t, q);
    }

    /**
     * Applies S dagger.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applySDag(Tableau t, long q) {
        return one("rm_pauli_apply_s_dag", t, q);
    }

    /**
     * Applies X.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applyX(Tableau t, long q) {
        return one("rm_pauli_apply_x", t, q);
    }

    /**
     * Applies Y.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applyY(Tableau t, long q) {
        return one("rm_pauli_apply_y", t, q);
    }

    /**
     * Applies Z.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applyZ(Tableau t, long q) {
        return one("rm_pauli_apply_z", t, q);
    }

    /**
     * Applies the square root of X.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applySqrtX(Tableau t, long q) {
        return one("rm_pauli_apply_sqrt_x", t, q);
    }

    /**
     * Applies the inverse of the square root of X.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applySqrtXDag(Tableau t, long q) {
        return one("rm_pauli_apply_sqrt_x_dag", t, q);
    }

    /**
     * Applies the square root of Y.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applySqrtY(Tableau t, long q) {
        return one("rm_pauli_apply_sqrt_y", t, q);
    }

    /**
     * Applies the inverse of the square root of Y.
     *
     * @param t the tableau
     * @param q the qubit
     * @return the new tableau
     */
    public static Tableau applySqrtYDag(Tableau t, long q) {
        return one("rm_pauli_apply_sqrt_y_dag", t, q);
    }

    /**
     * Applies CX.
     *
     * @param t the tableau
     * @param control the control qubit
     * @param target the target qubit
     * @return the new tableau
     */
    public static Tableau applyCx(Tableau t, long control, long target) {
        return two("rm_pauli_apply_cx", t, control, target);
    }

    /**
     * Applies CY.
     *
     * @param t the tableau
     * @param control the control qubit
     * @param target the target qubit
     * @return the new tableau
     */
    public static Tableau applyCy(Tableau t, long control, long target) {
        return two("rm_pauli_apply_cy", t, control, target);
    }

    /**
     * Applies CZ.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applyCz(Tableau t, long x, long y) {
        return two("rm_pauli_apply_cz", t, x, y);
    }

    /**
     * Applies SWAP.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applySwap(Tableau t, long x, long y) {
        return two("rm_pauli_apply_swap", t, x, y);
    }

    /**
     * Applies ISWAP.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applyIswap(Tableau t, long x, long y) {
        return two("rm_pauli_apply_iswap", t, x, y);
    }

    /**
     * Applies the inverse of ISWAP.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applyIswapDag(Tableau t, long x, long y) {
        return two("rm_pauli_apply_iswap_dag", t, x, y);
    }

    /**
     * Applies the square root of XX.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applySqrtXx(Tableau t, long x, long y) {
        return two("rm_pauli_apply_sqrt_xx", t, x, y);
    }

    /**
     * Applies the inverse of the square root of XX.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applySqrtXxDag(Tableau t, long x, long y) {
        return two("rm_pauli_apply_sqrt_xx_dag", t, x, y);
    }

    /**
     * Applies the square root of YY.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applySqrtYy(Tableau t, long x, long y) {
        return two("rm_pauli_apply_sqrt_yy", t, x, y);
    }

    /**
     * Applies the inverse of the square root of YY.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applySqrtYyDag(Tableau t, long x, long y) {
        return two("rm_pauli_apply_sqrt_yy_dag", t, x, y);
    }

    /**
     * Applies the square root of ZZ.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applySqrtZz(Tableau t, long x, long y) {
        return two("rm_pauli_apply_sqrt_zz", t, x, y);
    }

    /**
     * Applies the inverse of the square root of ZZ.
     *
     * @param t the tableau
     * @param x the first qubit
     * @param y the second qubit
     * @return the new tableau
     */
    public static Tableau applySqrtZzDag(Tableau t, long x, long y) {
        return two("rm_pauli_apply_sqrt_zz_dag", t, x, y);
    }

    /**
     * Returns the identity tableau.
     *
     * @param n the number of qubits
     * @return the tableau
     */
    public static Tableau tableauIdentity(int n) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab s = Native.Tab.empty(a, n);
            Native.call(a, "rm_pauli_tableau_identity", "p", s.seg);
            return s.get();
        }
    }

    /**
     * Tells whether tableau bits obey the symplectic rule.
     *
     * @param n the number of qubits
     * @param bits the bit words
     * @return true when the bits are symplectic
     */
    public static boolean isSymplectic(int n, long[] bits) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment b = a.allocate(8L * Math.max(1, bits.length), 8);
            MemorySegment.copy(bits, 0, b, ValueLayout.JAVA_LONG, 0, bits.length);
            MemorySegment out = a.allocate(4, 4);
            Native.call(a, "rm_pauli_is_symplectic", "zpzp", (long) n, b, (long) bits.length, out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Returns one row of a tableau.
     *
     * @param t the tableau
     * @param r the row, 0 to 2n - 1
     * @return the row as a Pauli string
     */
    public static PauliString tableauRow(Tableau t, long r) {
        try (Arena a = Arena.ofConfined()) {
            Native.Str out = Native.Str.empty(a, t.n());
            Native.call(a, "rm_pauli_tableau_row", "pzp", Native.Tab.of(a, t).seg, r, out.seg);
            return out.get();
        }
    }

    /**
     * Applies one gate.
     *
     * @param t the tableau
     * @param gate the gate
     * @return the new tableau
     */
    public static Tableau applyGate(Tableau t, Gate gate) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab s = Native.Tab.of(a, t);
            Native.call(a, "rm_pauli_apply_gate", "pp", s.seg, Native.gates(a, new Gate[] {gate}, 1));
            return s.get();
        }
    }

    /**
     * Applies a circuit.
     *
     * @param t the tableau
     * @param gates the gates, in time order
     * @return the new tableau
     */
    public static Tableau applyCircuit(Tableau t, Gate[] gates) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab s = Native.Tab.of(a, t);
            Native.call(a, "rm_pauli_apply_circuit", "ppz", s.seg, Native.gates(a, gates, 1), (long) gates.length);
            return s.get();
        }
    }

    /**
     * Returns C P C-dagger for the Clifford operation C of a tableau.
     *
     * @param t the tableau
     * @param p the string
     * @return the new string
     */
    public static PauliString conjugate(Tableau t, PauliString p) {
        try (Arena a = Arena.ofConfined()) {
            Native.Str out = Native.Str.empty(a, p.n());
            Native.call(a, "rm_pauli_conjugate", "ppp", Native.Tab.of(a, t).seg, Native.Str.of(a, p).seg, out.seg);
            return out.get();
        }
    }

    /**
     * Returns the string that the tableau maps to p.
     *
     * @param t the tableau
     * @param p the string
     * @return the new string
     */
    public static PauliString conjugateInverse(Tableau t, PauliString p) {
        try (Arena a = Arena.ofConfined()) {
            Native.Str out = Native.Str.empty(a, p.n());
            long work = 2 * Native.words(p.n());
            MemorySegment w = a.allocate(8 * Math.max(1, work), 8);
            Native.call(a, "rm_pauli_conjugate_inverse", "ppppz", Native.Tab.of(a, t).seg, Native.Str.of(a, p).seg,
                    out.seg, w, work);
            return out.get();
        }
    }

    /**
     * Returns the tableau of the first operation followed by the second.
     *
     * @param first the tableau that runs first
     * @param second the tableau that runs second
     * @return the composed tableau
     */
    public static Tableau compose(Tableau first, Tableau second) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab out = Native.Tab.empty(a, first.n());
            Native.call(a, "rm_pauli_compose", "ppp", Native.Tab.of(a, first).seg, Native.Tab.of(a, second).seg,
                    out.seg);
            return out.get();
        }
    }

    /**
     * Returns the inverse tableau.
     *
     * @param t the tableau
     * @return the inverse
     */
    public static Tableau inverse(Tableau t) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab out = Native.Tab.empty(a, t.n());
            Native.call(a, "rm_pauli_inverse", "pp", Native.Tab.of(a, t).seg, out.seg);
            return out.get();
        }
    }

    /**
     * Returns a random Clifford tableau. An exception from the source stops the call and is thrown again here.
     *
     * @param n the number of qubits
     * @param source the source of random 64-bit words
     * @return the tableau
     */
    public static Tableau randomClifford(int n, LongSupplier source) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab out = Native.Tab.empty(a, n);
            Native.Rng rng = new Native.Rng(a, source);
            try {
                Native.call(a, "rm_pauli_random_clifford", "ppp", out.seg, rng.stub, MemorySegment.NULL);
            } finally {
                rng.rethrow();
            }
            return out.get();
        }
    }

    /**
     * Returns a random Pauli string. An exception from the source stops the call and is thrown again here.
     *
     * @param n the number of qubits
     * @param source the source of random 64-bit words
     * @return the string
     */
    public static PauliString randomPauli(int n, LongSupplier source) {
        return randomString("rm_pauli_random_pauli", n, source);
    }

    /**
     * Returns a random Pauli string that is not the identity.
     *
     * @param n the number of qubits
     * @param source the source of random 64-bit words
     * @return the string
     */
    public static PauliString randomPauliNonidentity(int n, LongSupplier source) {
        return randomString("rm_pauli_random_pauli_nonidentity", n, source);
    }

    private static PauliString randomString(String fn, int n, LongSupplier source) {
        try (Arena a = Arena.ofConfined()) {
            Native.Str out = Native.Str.empty(a, n);
            Native.Rng rng = new Native.Rng(a, source);
            try {
                Native.call(a, fn, "ppp", out.seg, rng.stub, MemorySegment.NULL);
            } finally {
                rng.rethrow();
            }
            return out.get();
        }
    }

    /**
     * Returns a circuit that builds the tableau from the identity.
     *
     * @param t the tableau
     * @return the gates
     */
    public static Gate[] synthesize(Tableau t) {
        long bound = synthesisBound(t.n());
        try (Arena a = Arena.ofConfined()) {
            Native.Tab work = Native.Tab.empty(a, t.n());
            MemorySegment g = Native.gates(a, new Gate[0], bound);
            MemorySegment count = a.allocate(8, 8);
            Native.call(a, "rm_pauli_synthesize", "pppzp", Native.Tab.of(a, t).seg, work.seg, g, bound, count);
            return Native.readGates(g, count.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    private static PauliString parse(String fn, String s, int n, boolean sparse) {
        long length = s.getBytes(StandardCharsets.UTF_8).length;
        long words = Math.max(1, Native.words(sparse ? n : length));
        try (Arena a = Arena.ofConfined()) {
            Native.Str out = new Native.Str(a, 0, new long[0], new long[0], 0, words);
            MemorySegment text = Native.bytes(a, s);
            if (sparse) {
                Native.call(a, fn, "pzzpz", text, length, (long) n, out.seg, words);
            } else {
                Native.call(a, fn, "pzpz", text, length, out.seg, words);
            }
            return out.get();
        }
    }

    /**
     * Parses a Pauli string such as {@code -XZI}.
     *
     * @param s the text
     * @return the string
     */
    public static PauliString parsePauli(String s) {
        return parse("rm_pauli_parse_pauli", s, 0, false);
    }

    /**
     * Parses a Pauli string in the sparse form such as {@code -Y0*X1}.
     *
     * @param s the text
     * @param n the number of qubits
     * @return the string
     */
    public static PauliString parsePauliSparse(String s, int n) {
        return parse("rm_pauli_parse_pauli_sparse", s, n, true);
    }

    /**
     * Parses a Pauli string whose letters are in reverse order.
     *
     * @param s the text
     * @return the string
     */
    public static PauliString parsePauliReversed(String s) {
        return parse("rm_pauli_parse_pauli_reversed", s, 0, false);
    }

    private static String text(String fn, Arena a, MemorySegment object, long start) {
        long capacity = Math.max(16, start);
        while (true) {
            MemorySegment buf = a.allocate(capacity);
            MemorySegment len = a.allocate(8, 8);
            try {
                Native.call(a, fn, "ppzp", object, buf, capacity, len);
                return buf.getString(0);
            } catch (PauliException e) {
                if (e.kind() != ErrorKind.BUFFER_TOO_SMALL || capacity > (1L << 31)) {
                    throw e;
                }
                capacity *= 2;
            }
        }
    }

    /**
     * Writes a Pauli string as text.
     *
     * @param p the string
     * @return the text, such as {@code -XZI}
     */
    public static String writePauli(PauliString p) {
        try (Arena a = Arena.ofConfined()) {
            return text("rm_pauli_write_pauli", a, Native.Str.of(a, p).seg, p.n() + 3L);
        }
    }

    /**
     * Writes a Pauli string in the sparse form.
     *
     * @param p the string
     * @return the text, such as {@code -Y0*X1}
     */
    public static String writePauliSparse(PauliString p) {
        try (Arena a = Arena.ofConfined()) {
            return text("rm_pauli_write_pauli_sparse", a, Native.Str.of(a, p).seg, 8L * p.n() + 16);
        }
    }

    /**
     * Writes a Pauli string with the letters in reverse order.
     *
     * @param p the string
     * @return the text
     */
    public static String writePauliReversed(PauliString p) {
        try (Arena a = Arena.ofConfined()) {
            return text("rm_pauli_write_pauli_reversed", a, Native.Str.of(a, p).seg, p.n() + 3L);
        }
    }

    /**
     * Parses a tableau from its text form: 2n Pauli strings, separated by commas.
     *
     * @param s the text
     * @return the tableau
     */
    public static Tableau parseTableau(String s) {
        long commas = s.chars().filter(c -> c == ',').count();
        int n = (int) Math.min(Math.max(1, (commas + 1) / 2), MAX_QUBITS);
        long bitsLen = 4L * n * Native.words(n);
        long signsLen = Native.words(2L * n);
        long length = s.getBytes(StandardCharsets.UTF_8).length;
        try (Arena a = Arena.ofConfined()) {
            Native.Tab out = new Native.Tab(a, n, new long[0], new long[0], bitsLen, signsLen);
            Native.call(a, "rm_pauli_parse_tableau", "pzpzz", Native.bytes(a, s), length, out.seg, bitsLen, signsLen);
            return out.get();
        }
    }

    /**
     * Writes a tableau as text.
     *
     * @param t the tableau
     * @return the text
     */
    public static String writeTableau(Tableau t) {
        try (Arena a = Arena.ofConfined()) {
            return text("rm_pauli_write_tableau", a, Native.Tab.of(a, t).seg, 2L * t.n() * (t.n() + 2L));
        }
    }

    /**
     * Returns the version text of the C library.
     *
     * @return the version
     */
    public static String version() {
        return Native.version();
    }

    /**
     * Returns the inverse of a circuit.
     *
     * @param n the number of qubits
     * @param gates the gates
     * @return the inverse gates
     */
    public static Gate[] invertCircuit(int n, Gate[] gates) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.gates(a, new Gate[0], gates.length);
            Native.call(a, "rm_pauli_invert_circuit", "zpzpz", (long) n, Native.gates(a, gates, 1),
                    (long) gates.length, out, (long) gates.length);
            return Native.readGates(out, gates.length);
        }
    }

    /**
     * Removes neighbouring gates that cancel.
     *
     * @param n the number of qubits
     * @param gates the gates
     * @return the shorter circuit
     */
    public static Gate[] cancelInversePairs(int n, Gate[] gates) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment g = Native.gates(a, gates, 1);
            MemorySegment count = a.allocate(8, 8);
            Native.call(a, "rm_pauli_cancel_inverse_pairs", "zpzp", (long) n, g, (long) gates.length, count);
            return Native.readGates(g, count.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /**
     * Returns the string after a circuit acts on it.
     *
     * @param gates the gates
     * @param p the string
     * @return the new string
     */
    public static PauliString propagatePauli(Gate[] gates, PauliString p) {
        return propagate("rm_pauli_propagate_pauli", gates, p);
    }

    /**
     * Returns the string that a circuit maps to p.
     *
     * @param gates the gates
     * @param p the string
     * @return the new string
     */
    public static PauliString propagatePauliBack(Gate[] gates, PauliString p) {
        return propagate("rm_pauli_propagate_pauli_back", gates, p);
    }

    private static PauliString propagate(String fn, Gate[] gates, PauliString p) {
        try (Arena a = Arena.ofConfined()) {
            Native.Str s = Native.Str.of(a, p);
            Native.call(a, fn, "pzp", Native.gates(a, gates, 1), (long) gates.length, s.seg);
            return s.get();
        }
    }

    /**
     * Returns a circuit that turns a Pauli string into a single Z.
     *
     * @param p the string
     * @return the gates and the qubit that holds the Z
     */
    public static ZCircuit pauliToZCircuit(PauliString p) {
        long bound = pauliToZBound(p.n());
        try (Arena a = Arena.ofConfined()) {
            MemorySegment g = Native.gates(a, new Gate[0], bound);
            MemorySegment count = a.allocate(8, 8);
            MemorySegment target = a.allocate(8, 8);
            Native.call(a, "rm_pauli_pauli_to_z_circuit", "ppzpp", Native.Str.of(a, p).seg, g, bound, count, target);
            return new ZCircuit(Native.readGates(g, count.get(ValueLayout.JAVA_LONG, 0)),
                    target.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /**
     * Returns the number of work words that the measurement functions need.
     *
     * @param n the number of qubits
     * @return the number of words
     */
    public static long stateWorkLen(long n) {
        return size("rm_pauli_state_work_len", n);
    }

    /**
     * Returns the number of row words that {@link #stabilizerCanonicalForm} writes.
     *
     * @param n the number of qubits
     * @return the number of words
     */
    public static long canonicalRowsLen(long n) {
        return size("rm_pauli_canonical_rows_len", n);
    }

    /**
     * Makes the state of n qubits that are all in the state 0.
     *
     * @param n the number of qubits
     * @return the state as a tableau
     */
    public static Tableau zeroState(int n) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab s = Native.Tab.empty(a, n);
            Native.call(a, "rm_pauli_zero_state", "p", s.seg);
            return s.get();
        }
    }

    /**
     * Applies one gate to a state.
     *
     * @param t the state
     * @param gate the gate
     * @return the new state
     */
    public static Tableau stateApplyGate(Tableau t, Gate gate) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab s = Native.Tab.of(a, t);
            Native.call(a, "rm_pauli_state_apply_gate", "pp", s.seg, Native.gates(a, new Gate[] {gate}, 1));
            return s.get();
        }
    }

    /**
     * Applies gates to a state, in order.
     *
     * @param t the state
     * @param gates the gates, in time order
     * @return the new state
     */
    public static Tableau stateApplyCircuit(Tableau t, Gate[] gates) {
        try (Arena a = Arena.ofConfined()) {
            Native.Tab s = Native.Tab.of(a, t);
            Native.call(a, "rm_pauli_state_apply_circuit", "ppz", s.seg, Native.gates(a, gates, 1),
                    (long) gates.length);
            return s.get();
        }
    }

    private static Measurement measure(String fn, Tableau t, MemorySegment arg, Arena a, Native.Tab s, boolean bit) {
        long work = stateWorkLen(t.n());
        MemorySegment w = a.allocate(8 * Math.max(1, work), 8);
        MemorySegment out = a.allocate(8, 4);
        if (arg.byteSize() == 8) {
            Native.call(a, fn, "pzipzpp", s.seg, arg.get(ValueLayout.JAVA_LONG, 0), bit ? 1 : 0, w, work,
                    out, out.asSlice(4));
        } else {
            Native.call(a, fn, "ppipzpp", s.seg, arg, bit ? 1 : 0, w, work, out, out.asSlice(4));
        }
        return new Measurement(out.get(ValueLayout.JAVA_INT, 0) != 0, out.get(ValueLayout.JAVA_INT, 4) != 0,
                s.get());
    }

    /**
     * Measures one qubit in the Z basis.
     *
     * @param t the state
     * @param qubit the qubit
     * @param randomBit the outcome to use when it is random
     * @return the outcome and the new state
     */
    public static Measurement measureZ(Tableau t, long qubit, boolean randomBit) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment q = a.allocate(8, 8);
            q.set(ValueLayout.JAVA_LONG, 0, qubit);
            return measure("rm_pauli_measure_z", t, q, a, Native.Tab.of(a, t), randomBit);
        }
    }

    /**
     * Measures a Pauli string.
     *
     * @param t the state
     * @param p the string
     * @param randomBit the outcome to use when it is random
     * @return the outcome and the new state
     */
    public static Measurement measurePauli(Tableau t, PauliString p, boolean randomBit) {
        try (Arena a = Arena.ofConfined()) {
            return measure("rm_pauli_measure_pauli", t, Native.Str.of(a, p).seg, a, Native.Tab.of(a, t), randomBit);
        }
    }

    /**
     * Measures one qubit in the Z basis and sets it to the state 0.
     *
     * @param t the state
     * @param qubit the qubit
     * @param randomBit the outcome to use when it is random
     * @return the outcome and the new state
     */
    public static Measurement resetZ(Tableau t, long qubit, boolean randomBit) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment q = a.allocate(8, 8);
            q.set(ValueLayout.JAVA_LONG, 0, qubit);
            return measure("rm_pauli_reset_z", t, q, a, Native.Tab.of(a, t), randomBit);
        }
    }

    /**
     * Returns the expectation of a Pauli string in a state.
     *
     * @param t the state
     * @param p the string
     * @return -1, 0 or 1
     */
    public static int expectation(Tableau t, PauliString p) {
        try (Arena a = Arena.ofConfined()) {
            long work = stateWorkLen(t.n());
            MemorySegment w = a.allocate(8 * Math.max(1, work), 8);
            MemorySegment out = a.allocate(4, 4);
            Native.call(a, "rm_pauli_expectation", "pppzp", Native.Tab.of(a, t).seg, Native.Str.of(a, p).seg, w, work,
                    out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Returns the canonical stabilizer rows of a state.
     *
     * @param t the state
     * @return the row words, then the sign words, in two arrays
     */
    public static long[][] stabilizerCanonicalForm(Tableau t) {
        try (Arena a = Arena.ofConfined()) {
            long rowsLen = canonicalRowsLen(t.n());
            long signsLen = Native.words(t.n());
            MemorySegment rows = a.allocate(8 * Math.max(1, rowsLen), 8);
            MemorySegment signs = a.allocate(8 * Math.max(1, signsLen), 8);
            Native.call(a, "rm_pauli_stabilizer_canonical_form", "ppzpz", Native.Tab.of(a, t).seg, rows, rowsLen,
                    signs, signsLen);
            long[][] out = {new long[(int) rowsLen], new long[(int) signsLen]};
            MemorySegment.copy(rows, ValueLayout.JAVA_LONG, 0, out[0], 0, out[0].length);
            MemorySegment.copy(signs, ValueLayout.JAVA_LONG, 0, out[1], 0, out[1].length);
            return out;
        }
    }

    /**
     * Tells whether two states have the same stabilizer group.
     *
     * @param x the first state
     * @param y the second state
     * @return true when they are equal
     */
    public static boolean statesEqual(Tableau x, Tableau y) {
        try (Arena a = Arena.ofConfined()) {
            long work = stateWorkLen(x.n());
            MemorySegment w = a.allocate(8 * Math.max(1, work), 8);
            MemorySegment out = a.allocate(4, 4);
            Native.call(a, "rm_pauli_states_equal", "pppzp", Native.Tab.of(a, x).seg, Native.Tab.of(a, y).seg, w, work,
                    out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }
}
