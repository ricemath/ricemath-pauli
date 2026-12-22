package com.ricemath.pauli;

import java.util.Arrays;

/**
 * A Clifford tableau on n qubits.
 *
 * @param n the number of qubits
 * @param bits the bit words, see {@link Pauli#tableauBitsLen(long)}
 * @param signs the sign words, see {@link Pauli#tableauSignsLen(long)}
 */
public record Tableau(int n, long[] bits, long[] signs) {
    /** Makes a copy of the arrays so that the record does not change. */
    public Tableau {
        bits = bits.clone();
        signs = signs.clone();
    }

    /**
     * Returns the bit words.
     *
     * @return a copy of the words
     */
    @Override
    public long[] bits() {
        return bits.clone();
    }

    /**
     * Returns the sign words.
     *
     * @return a copy of the words
     */
    @Override
    public long[] signs() {
        return signs.clone();
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Tableau t && n == t.n && Arrays.equals(bits, t.bits) && Arrays.equals(signs, t.signs);
    }

    @Override
    public int hashCode() {
        return 31 * (31 * n + Arrays.hashCode(bits)) + Arrays.hashCode(signs);
    }

    @Override
    public String toString() {
        return Pauli.writeTableau(this);
    }
}
