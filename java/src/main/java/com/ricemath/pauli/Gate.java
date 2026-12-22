package com.ricemath.pauli;

/**
 * One gate of a circuit.
 *
 * @param kind the gate kind, one of the {@code Pauli.GATE_*} constants
 * @param a the first qubit
 * @param b the second qubit (0 for a gate on one qubit)
 */
public record Gate(int kind, long a, long b) {
}
