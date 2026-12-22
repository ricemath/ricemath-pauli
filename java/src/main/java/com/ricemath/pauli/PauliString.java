package com.ricemath.pauli;

import java.util.Arrays;

/**
 * A Pauli string on n qubits. Qubit q is bit q % 64 of word q / 64 of x and z.
 *
 * @param n the number of qubits
 * @param x the X bits, in words
 * @param z the Z bits, in words
 * @param phase the phase exponent: 0 is +1, 1 is +i, 2 is -1, 3 is -i
 */
public record PauliString(int n, long[] x, long[] z, int phase) {
    /** Makes a copy of the arrays so that the record does not change. */
    public PauliString {
        x = x.clone();
        z = z.clone();
    }

    /**
     * Returns the X words.
     *
     * @return a copy of the words
     */
    @Override
    public long[] x() {
        return x.clone();
    }

    /**
     * Returns the Z words.
     *
     * @return a copy of the words
     */
    @Override
    public long[] z() {
        return z.clone();
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof PauliString p && n == p.n && phase == p.phase && Arrays.equals(x, p.x)
                && Arrays.equals(z, p.z);
    }

    @Override
    public int hashCode() {
        return 31 * (31 * (31 * n + phase) + Arrays.hashCode(x)) + Arrays.hashCode(z);
    }

    @Override
    public String toString() {
        return Pauli.writePauli(this);
    }
}
