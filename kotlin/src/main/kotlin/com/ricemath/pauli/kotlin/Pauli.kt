package com.ricemath.pauli.kotlin

import com.ricemath.pauli.ErrorKind as JavaErrorKind
import com.ricemath.pauli.Gate as JavaGate
import com.ricemath.pauli.Measurement as JavaMeasurement
import com.ricemath.pauli.Pauli as JavaPauli
import com.ricemath.pauli.PauliException as JavaPauliException
import com.ricemath.pauli.PauliString as JavaPauliString
import com.ricemath.pauli.Tableau as JavaTableau
import com.ricemath.pauli.ZCircuit as JavaZCircuit
import java.util.function.LongSupplier

// This file is a thin layer over the Java class `com.ricemath.pauli.Pauli`.
// It does no calculation and makes no native call of its own.

/** A Pauli string: the fields `n`, `x`, `z` and `phase`. */
typealias PauliString = JavaPauliString

/** A Clifford tableau: the fields `n`, `bits` and `signs`. */
typealias Tableau = JavaTableau

/** One gate: the fields `kind`, `a` and `b`. */
typealias Gate = JavaGate

/** The result of a measurement: the fields `outcome`, `random` and `state`. */
typealias Measurement = JavaMeasurement

/** A circuit that makes a Pauli string from Z: the fields `gates` and `target`. */
typealias ZCircuit = JavaZCircuit

/** The exception that the library throws when it rejects an input. */
typealias PauliException = JavaPauliException

/** The kind of an error. */
typealias ErrorKind = JavaErrorKind

/** The constant `LETTER_I` of the library. */
const val LETTER_I: Int = JavaPauli.LETTER_I

/** The constant `LETTER_X` of the library. */
const val LETTER_X: Int = JavaPauli.LETTER_X

/** The constant `LETTER_Y` of the library. */
const val LETTER_Y: Int = JavaPauli.LETTER_Y

/** The constant `LETTER_Z` of the library. */
const val LETTER_Z: Int = JavaPauli.LETTER_Z

/** The constant `GATE_H` of the library. */
const val GATE_H: Int = JavaPauli.GATE_H

/** The constant `GATE_S` of the library. */
const val GATE_S: Int = JavaPauli.GATE_S

/** The constant `GATE_S_DAG` of the library. */
const val GATE_S_DAG: Int = JavaPauli.GATE_S_DAG

/** The constant `GATE_X` of the library. */
const val GATE_X: Int = JavaPauli.GATE_X

/** The constant `GATE_Y` of the library. */
const val GATE_Y: Int = JavaPauli.GATE_Y

/** The constant `GATE_Z` of the library. */
const val GATE_Z: Int = JavaPauli.GATE_Z

/** The constant `GATE_CX` of the library. */
const val GATE_CX: Int = JavaPauli.GATE_CX

/** The constant `GATE_CZ` of the library. */
const val GATE_CZ: Int = JavaPauli.GATE_CZ

/** The constant `GATE_SWAP` of the library. */
const val GATE_SWAP: Int = JavaPauli.GATE_SWAP

/** The constant `MAX_QUBITS` of the library. */
const val MAX_QUBITS: Int = JavaPauli.MAX_QUBITS

/**
 * Returns the number of 64-bit words for n qubits.
 *
 * @param n the number of qubits
 * @return the number of words
 */
fun words(n: Long): Long =
    JavaPauli.words(n)

/**
 * Returns the length of the bits storage of a tableau.
 *
 * @param n the number of qubits
 * @return the number of words
 */
fun tableauBitsLen(n: Long): Long =
    JavaPauli.tableauBitsLen(n)

/**
 * Returns the length of the signs storage of a tableau.
 *
 * @param n the number of qubits
 * @return the number of words
 */
fun tableauSignsLen(n: Long): Long =
    JavaPauli.tableauSignsLen(n)

/**
 * Returns the largest number of gates that synthesis can need.
 *
 * @param n the number of qubits
 * @return the bound
 */
fun synthesisBound(n: Long): Long =
    JavaPauli.synthesisBound(n)

/**
 * Returns the largest number of gates of a circuit from a Pauli string to a Z.
 *
 * @param n the number of qubits
 * @return the bound
 */
fun pauliToZBound(n: Long): Long =
    JavaPauli.pauliToZBound(n)

/**
 * Returns the identity Pauli string.
 *
 * @param n the number of qubits
 * @return the string
 */
fun identity(n: Int): PauliString =
    JavaPauli.identity(n)

/**
 * Returns the letter of a qubit.
 *
 * @param p the string
 * @param q the qubit
 * @return one of the {@code LETTER_*} constants
 */
fun letter(p: PauliString, q: Long): Int =
    JavaPauli.letter(p, q)

/**
 * Returns a string with one letter changed.
 *
 * @param p the string
 * @param q the qubit
 * @param letter one of the {@code LETTER_*} constants
 * @return the new string
 */
fun setLetter(p: PauliString, q: Long, letter: Int): PauliString =
    JavaPauli.setLetter(p, q, letter)

/**
 * Returns the number of qubits where the string is not I.
 *
 * @param p the string
 * @return the weight
 */
fun weight(p: PauliString): Long =
    JavaPauli.weight(p)

/**
 * Returns the qubits where the string is not I.
 *
 * @param p the string
 * @return the qubits, in order
 */
fun support(p: PauliString): LongArray =
    JavaPauli.support(p)

/**
 * Returns the product of two strings.
 *
 * @param x the first string
 * @param y the second string
 * @return the product
 */
fun product(x: PauliString, y: PauliString): PauliString =
    JavaPauli.product(x, y)

/**
 * Returns the symplectic inner product of two strings.
 *
 * @param x the first string
 * @param y the second string
 * @return 0 or 1
 */
fun symplecticInnerProduct(x: PauliString, y: PauliString): Int =
    JavaPauli.symplecticInnerProduct(x, y)

/**
 * Tells whether two strings commute.
 *
 * @param x the first string
 * @param y the second string
 * @return true when they commute
 */
fun commutes(x: PauliString, y: PauliString): Boolean =
    JavaPauli.commutes(x, y)

/**
 * Applies H.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applyH(t: Tableau, q: Long): Tableau =
    JavaPauli.applyH(t, q)

/**
 * Applies S.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applyS(t: Tableau, q: Long): Tableau =
    JavaPauli.applyS(t, q)

/**
 * Applies S dagger.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applySDag(t: Tableau, q: Long): Tableau =
    JavaPauli.applySDag(t, q)

/**
 * Applies X.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applyX(t: Tableau, q: Long): Tableau =
    JavaPauli.applyX(t, q)

/**
 * Applies Y.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applyY(t: Tableau, q: Long): Tableau =
    JavaPauli.applyY(t, q)

/**
 * Applies Z.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applyZ(t: Tableau, q: Long): Tableau =
    JavaPauli.applyZ(t, q)

/**
 * Applies the square root of X.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applySqrtX(t: Tableau, q: Long): Tableau =
    JavaPauli.applySqrtX(t, q)

/**
 * Applies the inverse of the square root of X.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applySqrtXDag(t: Tableau, q: Long): Tableau =
    JavaPauli.applySqrtXDag(t, q)

/**
 * Applies the square root of Y.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applySqrtY(t: Tableau, q: Long): Tableau =
    JavaPauli.applySqrtY(t, q)

/**
 * Applies the inverse of the square root of Y.
 *
 * @param t the tableau
 * @param q the qubit
 * @return the new tableau
 */
fun applySqrtYDag(t: Tableau, q: Long): Tableau =
    JavaPauli.applySqrtYDag(t, q)

/**
 * Applies CX.
 *
 * @param t the tableau
 * @param control the control qubit
 * @param target the target qubit
 * @return the new tableau
 */
fun applyCx(t: Tableau, control: Long, target: Long): Tableau =
    JavaPauli.applyCx(t, control, target)

/**
 * Applies CY.
 *
 * @param t the tableau
 * @param control the control qubit
 * @param target the target qubit
 * @return the new tableau
 */
fun applyCy(t: Tableau, control: Long, target: Long): Tableau =
    JavaPauli.applyCy(t, control, target)

/**
 * Applies CZ.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applyCz(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applyCz(t, x, y)

/**
 * Applies SWAP.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applySwap(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applySwap(t, x, y)

/**
 * Applies ISWAP.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applyIswap(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applyIswap(t, x, y)

/**
 * Applies the inverse of ISWAP.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applyIswapDag(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applyIswapDag(t, x, y)

/**
 * Applies the square root of XX.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applySqrtXx(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applySqrtXx(t, x, y)

/**
 * Applies the inverse of the square root of XX.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applySqrtXxDag(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applySqrtXxDag(t, x, y)

/**
 * Applies the square root of YY.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applySqrtYy(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applySqrtYy(t, x, y)

/**
 * Applies the inverse of the square root of YY.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applySqrtYyDag(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applySqrtYyDag(t, x, y)

/**
 * Applies the square root of ZZ.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applySqrtZz(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applySqrtZz(t, x, y)

/**
 * Applies the inverse of the square root of ZZ.
 *
 * @param t the tableau
 * @param x the first qubit
 * @param y the second qubit
 * @return the new tableau
 */
fun applySqrtZzDag(t: Tableau, x: Long, y: Long): Tableau =
    JavaPauli.applySqrtZzDag(t, x, y)

/**
 * Returns the identity tableau.
 *
 * @param n the number of qubits
 * @return the tableau
 */
fun tableauIdentity(n: Int): Tableau =
    JavaPauli.tableauIdentity(n)

/**
 * Tells whether tableau bits obey the symplectic rule.
 *
 * @param n the number of qubits
 * @param bits the bit words
 * @return true when the bits are symplectic
 */
fun isSymplectic(n: Int, bits: LongArray): Boolean =
    JavaPauli.isSymplectic(n, bits)

/**
 * Returns one row of a tableau.
 *
 * @param t the tableau
 * @param r the row, 0 to 2n - 1
 * @return the row as a Pauli string
 */
fun tableauRow(t: Tableau, r: Long): PauliString =
    JavaPauli.tableauRow(t, r)

/**
 * Applies one gate.
 *
 * @param t the tableau
 * @param gate the gate
 * @return the new tableau
 */
fun applyGate(t: Tableau, gate: Gate): Tableau =
    JavaPauli.applyGate(t, gate)

/**
 * Applies a circuit.
 *
 * @param t the tableau
 * @param gates the gates, in time order
 * @return the new tableau
 */
fun applyCircuit(t: Tableau, gates: Array<Gate>): Tableau =
    JavaPauli.applyCircuit(t, gates)

/**
 * Returns C P C-dagger for the Clifford operation C of a tableau.
 *
 * @param t the tableau
 * @param p the string
 * @return the new string
 */
fun conjugate(t: Tableau, p: PauliString): PauliString =
    JavaPauli.conjugate(t, p)

/**
 * Returns the string that the tableau maps to p.
 *
 * @param t the tableau
 * @param p the string
 * @return the new string
 */
fun conjugateInverse(t: Tableau, p: PauliString): PauliString =
    JavaPauli.conjugateInverse(t, p)

/**
 * Returns the tableau of the first operation followed by the second.
 *
 * @param first the tableau that runs first
 * @param second the tableau that runs second
 * @return the composed tableau
 */
fun compose(first: Tableau, second: Tableau): Tableau =
    JavaPauli.compose(first, second)

/**
 * Returns the inverse tableau.
 *
 * @param t the tableau
 * @return the inverse
 */
fun inverse(t: Tableau): Tableau =
    JavaPauli.inverse(t)

/**
 * Returns a random Clifford tableau. An exception from the source stops the call and is thrown again here.
 *
 * @param n the number of qubits
 * @param source the source of random 64-bit words
 * @return the tableau
 */
fun randomClifford(n: Int, source: () -> Long): Tableau =
    JavaPauli.randomClifford(n, LongSupplier(source))

/**
 * Returns a random Pauli string. An exception from the source stops the call and is thrown again here.
 *
 * @param n the number of qubits
 * @param source the source of random 64-bit words
 * @return the string
 */
fun randomPauli(n: Int, source: () -> Long): PauliString =
    JavaPauli.randomPauli(n, LongSupplier(source))

/**
 * Returns a random Pauli string that is not the identity.
 *
 * @param n the number of qubits
 * @param source the source of random 64-bit words
 * @return the string
 */
fun randomPauliNonidentity(n: Int, source: () -> Long): PauliString =
    JavaPauli.randomPauliNonidentity(n, LongSupplier(source))

/**
 * Returns a circuit that builds the tableau from the identity.
 *
 * @param t the tableau
 * @return the gates
 */
fun synthesize(t: Tableau): Array<Gate> =
    JavaPauli.synthesize(t)

/**
 * Parses a Pauli string such as {@code -XZI}.
 *
 * @param s the text
 * @return the string
 */
fun parsePauli(s: String): PauliString =
    JavaPauli.parsePauli(s)

/**
 * Parses a Pauli string in the sparse form such as {@code -Y0*X1}.
 *
 * @param s the text
 * @param n the number of qubits
 * @return the string
 */
fun parsePauliSparse(s: String, n: Int): PauliString =
    JavaPauli.parsePauliSparse(s, n)

/**
 * Parses a Pauli string whose letters are in reverse order.
 *
 * @param s the text
 * @return the string
 */
fun parsePauliReversed(s: String): PauliString =
    JavaPauli.parsePauliReversed(s)

/**
 * Writes a Pauli string as text.
 *
 * @param p the string
 * @return the text, such as {@code -XZI}
 */
fun writePauli(p: PauliString): String =
    JavaPauli.writePauli(p)

/**
 * Writes a Pauli string in the sparse form.
 *
 * @param p the string
 * @return the text, such as {@code -Y0*X1}
 */
fun writePauliSparse(p: PauliString): String =
    JavaPauli.writePauliSparse(p)

/**
 * Writes a Pauli string with the letters in reverse order.
 *
 * @param p the string
 * @return the text
 */
fun writePauliReversed(p: PauliString): String =
    JavaPauli.writePauliReversed(p)

/**
 * Parses a tableau from its text form: 2n Pauli strings, separated by commas.
 *
 * @param s the text
 * @return the tableau
 */
fun parseTableau(s: String): Tableau =
    JavaPauli.parseTableau(s)

/**
 * Writes a tableau as text.
 *
 * @param t the tableau
 * @return the text
 */
fun writeTableau(t: Tableau): String =
    JavaPauli.writeTableau(t)

/**
 * Returns the version text of the C library.
 *
 * @return the version
 */
fun version(): String =
    JavaPauli.version()

/**
 * Returns the inverse of a circuit.
 *
 * @param n the number of qubits
 * @param gates the gates
 * @return the inverse gates
 */
fun invertCircuit(n: Int, gates: Array<Gate>): Array<Gate> =
    JavaPauli.invertCircuit(n, gates)

/**
 * Removes neighbouring gates that cancel.
 *
 * @param n the number of qubits
 * @param gates the gates
 * @return the shorter circuit
 */
fun cancelInversePairs(n: Int, gates: Array<Gate>): Array<Gate> =
    JavaPauli.cancelInversePairs(n, gates)

/**
 * Returns the string after a circuit acts on it.
 *
 * @param gates the gates
 * @param p the string
 * @return the new string
 */
fun propagatePauli(gates: Array<Gate>, p: PauliString): PauliString =
    JavaPauli.propagatePauli(gates, p)

/**
 * Returns the string that a circuit maps to p.
 *
 * @param gates the gates
 * @param p the string
 * @return the new string
 */
fun propagatePauliBack(gates: Array<Gate>, p: PauliString): PauliString =
    JavaPauli.propagatePauliBack(gates, p)

/**
 * Returns a circuit that turns a Pauli string into a single Z.
 *
 * @param p the string
 * @return the gates and the qubit that holds the Z
 */
fun pauliToZCircuit(p: PauliString): ZCircuit =
    JavaPauli.pauliToZCircuit(p)

/**
 * Returns the number of work words that the measurement functions need.
 *
 * @param n the number of qubits
 * @return the number of words
 */
fun stateWorkLen(n: Long): Long =
    JavaPauli.stateWorkLen(n)

/**
 * Returns the number of row words that {@link #stabilizerCanonicalForm} writes.
 *
 * @param n the number of qubits
 * @return the number of words
 */
fun canonicalRowsLen(n: Long): Long =
    JavaPauli.canonicalRowsLen(n)

/**
 * Makes the state of n qubits that are all in the state 0.
 *
 * @param n the number of qubits
 * @return the state as a tableau
 */
fun zeroState(n: Int): Tableau =
    JavaPauli.zeroState(n)

/**
 * Applies one gate to a state.
 *
 * @param t the state
 * @param gate the gate
 * @return the new state
 */
fun stateApplyGate(t: Tableau, gate: Gate): Tableau =
    JavaPauli.stateApplyGate(t, gate)

/**
 * Applies gates to a state, in order.
 *
 * @param t the state
 * @param gates the gates, in time order
 * @return the new state
 */
fun stateApplyCircuit(t: Tableau, gates: Array<Gate>): Tableau =
    JavaPauli.stateApplyCircuit(t, gates)

/**
 * Measures one qubit in the Z basis.
 *
 * @param t the state
 * @param qubit the qubit
 * @param randomBit the outcome to use when it is random
 * @return the outcome and the new state
 */
fun measureZ(t: Tableau, qubit: Long, randomBit: Boolean = false): Measurement =
    JavaPauli.measureZ(t, qubit, randomBit)

/**
 * Measures a Pauli string.
 *
 * @param t the state
 * @param p the string
 * @param randomBit the outcome to use when it is random
 * @return the outcome and the new state
 */
fun measurePauli(t: Tableau, p: PauliString, randomBit: Boolean = false): Measurement =
    JavaPauli.measurePauli(t, p, randomBit)

/**
 * Measures one qubit in the Z basis and sets it to the state 0.
 *
 * @param t the state
 * @param qubit the qubit
 * @param randomBit the outcome to use when it is random
 * @return the outcome and the new state
 */
fun resetZ(t: Tableau, qubit: Long, randomBit: Boolean = false): Measurement =
    JavaPauli.resetZ(t, qubit, randomBit)

/**
 * Returns the expectation of a Pauli string in a state.
 *
 * @param t the state
 * @param p the string
 * @return -1, 0 or 1
 */
fun expectation(t: Tableau, p: PauliString): Int =
    JavaPauli.expectation(t, p)

/**
 * Returns the canonical stabilizer rows of a state.
 *
 * @param t the state
 * @return the row words, then the sign words, in two arrays
 */
fun stabilizerCanonicalForm(t: Tableau): Array<LongArray> =
    JavaPauli.stabilizerCanonicalForm(t)

/**
 * Tells whether two states have the same stabilizer group.
 *
 * @param x the first state
 * @param y the second state
 * @return true when they are equal
 */
fun statesEqual(x: Tableau, y: Tableau): Boolean =
    JavaPauli.statesEqual(x, y)
