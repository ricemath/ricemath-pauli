package com.ricemath.pauli;

/**
 * The result of {@link Pauli#pauliToZCircuit(PauliString)}.
 *
 * @param gates the gates of the circuit
 * @param target the qubit that holds the Z at the end
 */
public record ZCircuit(Gate[] gates, long target) {
}
