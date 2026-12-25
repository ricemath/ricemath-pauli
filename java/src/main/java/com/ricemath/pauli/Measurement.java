package com.ricemath.pauli;

/**
 * The result of a measurement of a stabilizer state.
 *
 * @param outcome true when the outcome is the eigenvalue -1
 * @param random true when the outcome was random (probability 1/2)
 * @param state the state after the measurement
 */
public record Measurement(boolean outcome, boolean random, Tableau state) {
}
