<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** The functions of the package. All methods are static; values are immutable. */
final class Pauli
{
    public const LETTER_I = 0;
    public const LETTER_X = 1;
    public const LETTER_Y = 2;
    public const LETTER_Z = 3;
    public const GATE_H = 0;
    public const GATE_S = 1;
    public const GATE_S_DAG = 2;
    public const GATE_X = 3;
    public const GATE_Y = 4;
    public const GATE_Z = 5;
    public const GATE_CX = 6;
    public const GATE_CZ = 7;
    public const GATE_SWAP = 8;
    public const MAX_QUBITS = 16384;

    private function __construct()
    {
    }

    private static function oneQubit(string $fn, Tableau $t, int $q): Tableau
    {
        $s = Native::tab($t);
        Native::call($fn, $s->ptr(), $q);
        return Native::readTab($s);
    }

    private static function twoQubits(string $fn, Tableau $t, int $a, int $b): Tableau
    {
        $s = Native::tab($t);
        Native::call($fn, $s->ptr(), $a, $b);
        return Native::readTab($s);
    }

    /** Return the number of 64-bit words for n qubits. */
    public static function words(int $n): int
    {
        return Native::size('rm_pauli_words', $n);
    }

    /** Return the length of the bits storage of a tableau for n qubits. */
    public static function tableauBitsLen(int $n): int
    {
        return Native::size('rm_pauli_tableau_bits_len', $n);
    }

    /** Return the length of the signs storage of a tableau for n qubits. */
    public static function tableauSignsLen(int $n): int
    {
        return Native::size('rm_pauli_tableau_signs_len', $n);
    }

    /** Return the largest number of gates that synthesize gives for n qubits. */
    public static function synthesisBound(int $n): int
    {
        return Native::size('rm_pauli_synthesis_bound', $n);
    }

    /** Return the largest number of gates of pauliToZCircuit for n qubits. */
    public static function pauliToZBound(int $n): int
    {
        return Native::size('rm_pauli_pauli_to_z_bound', $n);
    }

    /** Return the length of the work storage of the state functions for n qubits. */
    public static function stateWorkLen(int $n): int
    {
        return Native::size('rm_pauli_state_work_len', $n);
    }

    /** Return the length of the rows of stabilizerCanonicalForm for n qubits. */
    public static function canonicalRowsLen(int $n): int
    {
        return Native::size('rm_pauli_canonical_rows_len', $n);
    }

    /** Return the identity Pauli string for n qubits. */
    public static function identity(int $n): PauliString
    {
        $s = Native::strEmpty($n);
        Native::call('rm_pauli_identity', $s->ptr());
        return Native::readStr($s);
    }

    /** Return the letter of qubit $q: one of the LETTER_ constants. */
    public static function letter(PauliString $p, int $q): int
    {
        $out = Native::int32();
        Native::call('rm_pauli_letter', Native::str($p)->ptr(), $q, \FFI::addr($out));
        return (int) $out->cdata;
    }

    /** Return a string with the letter of qubit $q changed. */
    public static function setLetter(PauliString $p, int $q, int $letter): PauliString
    {
        $s = Native::str($p);
        Native::call('rm_pauli_set_letter', $s->ptr(), $q, $letter);
        return Native::readStr($s);
    }

    /** Return the number of qubits where the string is not I. */
    public static function weight(PauliString $p): int
    {
        $out = Native::sizeT();
        Native::call('rm_pauli_weight', Native::str($p)->ptr(), \FFI::addr($out));
        return (int) $out->cdata;
    }

    /**
     * Return the qubits where the string is not I, in order.
     *
     * @return list<int>
     */
    public static function support(PauliString $p): array
    {
        $out = Native::ffi()->new('size_t[' . max(1, $p->n) . ']');
        $count = Native::sizeT();
        Native::call('rm_pauli_support', Native::str($p)->ptr(), $out, $p->n, \FFI::addr($count));
        return Native::readU64($out, (int) $count->cdata);
    }

    /** Return the product of two strings. */
    public static function product(PauliString $a, PauliString $b): PauliString
    {
        $out = Native::strEmpty($a->n);
        Native::call('rm_pauli_product', Native::str($a)->ptr(), Native::str($b)->ptr(), $out->ptr());
        return Native::readStr($out);
    }

    /** Return the symplectic inner product of two strings: 0 or 1. */
    public static function symplecticInnerProduct(PauliString $a, PauliString $b): int
    {
        $out = Native::ffi()->new('uint8_t');
        Native::call(
            'rm_pauli_symplectic_inner_product',
            Native::str($a)->ptr(),
            Native::str($b)->ptr(),
            \FFI::addr($out),
        );
        return (int) $out->cdata;
    }

    /** Tell whether two strings commute. */
    public static function commutes(PauliString $a, PauliString $b): bool
    {
        $out = Native::int32();
        Native::call('rm_pauli_commutes', Native::str($a)->ptr(), Native::str($b)->ptr(), \FFI::addr($out));
        return $out->cdata !== 0;
    }

    /** Apply the gate H to qubit $q; return the new tableau. */
    public static function applyH(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_h', $t, $q);
    }

    /** Apply the gate S to qubit $q; return the new tableau. */
    public static function applyS(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_s', $t, $q);
    }

    /** Apply the gate S_DAG to qubit $q; return the new tableau. */
    public static function applySDag(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_s_dag', $t, $q);
    }

    /** Apply the gate X to qubit $q; return the new tableau. */
    public static function applyX(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_x', $t, $q);
    }

    /** Apply the gate Y to qubit $q; return the new tableau. */
    public static function applyY(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_y', $t, $q);
    }

    /** Apply the gate Z to qubit $q; return the new tableau. */
    public static function applyZ(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_z', $t, $q);
    }

    /** Apply the gate SQRT_X to qubit $q; return the new tableau. */
    public static function applySqrtX(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_sqrt_x', $t, $q);
    }

    /** Apply the gate SQRT_X_DAG to qubit $q; return the new tableau. */
    public static function applySqrtXDag(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_sqrt_x_dag', $t, $q);
    }

    /** Apply the gate SQRT_Y to qubit $q; return the new tableau. */
    public static function applySqrtY(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_sqrt_y', $t, $q);
    }

    /** Apply the gate SQRT_Y_DAG to qubit $q; return the new tableau. */
    public static function applySqrtYDag(Tableau $t, int $q): Tableau
    {
        return self::oneQubit('rm_pauli_apply_sqrt_y_dag', $t, $q);
    }

    /** Apply the gate CX to the qubits $control and $target; return the new tableau. */
    public static function applyCx(Tableau $t, int $control, int $target): Tableau
    {
        return self::twoQubits('rm_pauli_apply_cx', $t, $control, $target);
    }

    /** Apply the gate CY to the qubits $control and $target; return the new tableau. */
    public static function applyCy(Tableau $t, int $control, int $target): Tableau
    {
        return self::twoQubits('rm_pauli_apply_cy', $t, $control, $target);
    }

    /** Apply the gate CZ to the qubits $a and $b; return the new tableau. */
    public static function applyCz(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_cz', $t, $a, $b);
    }

    /** Apply the gate SWAP to the qubits $a and $b; return the new tableau. */
    public static function applySwap(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_swap', $t, $a, $b);
    }

    /** Apply the gate ISWAP to the qubits $a and $b; return the new tableau. */
    public static function applyIswap(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_iswap', $t, $a, $b);
    }

    /** Apply the gate ISWAP_DAG to the qubits $a and $b; return the new tableau. */
    public static function applyIswapDag(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_iswap_dag', $t, $a, $b);
    }

    /** Apply the gate SQRT_XX to the qubits $a and $b; return the new tableau. */
    public static function applySqrtXx(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_sqrt_xx', $t, $a, $b);
    }

    /** Apply the gate SQRT_XX_DAG to the qubits $a and $b; return the new tableau. */
    public static function applySqrtXxDag(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_sqrt_xx_dag', $t, $a, $b);
    }

    /** Apply the gate SQRT_YY to the qubits $a and $b; return the new tableau. */
    public static function applySqrtYy(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_sqrt_yy', $t, $a, $b);
    }

    /** Apply the gate SQRT_YY_DAG to the qubits $a and $b; return the new tableau. */
    public static function applySqrtYyDag(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_sqrt_yy_dag', $t, $a, $b);
    }

    /** Apply the gate SQRT_ZZ to the qubits $a and $b; return the new tableau. */
    public static function applySqrtZz(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_sqrt_zz', $t, $a, $b);
    }

    /** Apply the gate SQRT_ZZ_DAG to the qubits $a and $b; return the new tableau. */
    public static function applySqrtZzDag(Tableau $t, int $a, int $b): Tableau
    {
        return self::twoQubits('rm_pauli_apply_sqrt_zz_dag', $t, $a, $b);
    }

    /** Return the identity tableau for n qubits. */
    public static function tableauIdentity(int $n): Tableau
    {
        $s = Native::tabEmpty($n);
        Native::call('rm_pauli_tableau_identity', $s->ptr());
        return Native::readTab($s);
    }

    /**
     * Tell whether tableau bits obey the symplectic rule.
     *
     * @param list<int> $bits
     */
    public static function isSymplectic(int $n, array $bits): bool
    {
        $b = Native::u64($bits, count($bits));
        $out = Native::int32();
        Native::call('rm_pauli_is_symplectic', $n, $b, count($bits), \FFI::addr($out));
        return $out->cdata !== 0;
    }

    /** Return row $r (0 to 2n - 1) of a tableau as a Pauli string. */
    public static function tableauRow(Tableau $t, int $r): PauliString
    {
        $out = Native::strEmpty($t->n);
        Native::call('rm_pauli_tableau_row', Native::tab($t)->ptr(), $r, $out->ptr());
        return Native::readStr($out);
    }

    /** Apply one gate; return the new tableau. */
    public static function applyGate(Tableau $t, Gate $gate): Tableau
    {
        $s = Native::tab($t);
        $g = Native::gates([$gate]);
        Native::call('rm_pauli_apply_gate', $s->ptr(), \FFI::addr($g[0]));
        return Native::readTab($s);
    }

    /**
     * Apply a circuit; return the new tableau.
     *
     * @param list<Gate> $gates
     */
    public static function applyCircuit(Tableau $t, array $gates): Tableau
    {
        $s = Native::tab($t);
        Native::call('rm_pauli_apply_circuit', $s->ptr(), Native::gates($gates), count($gates));
        return Native::readTab($s);
    }

    /** Return the image of a Pauli string under a tableau. */
    public static function conjugate(Tableau $t, PauliString $p): PauliString
    {
        $out = Native::strEmpty($p->n);
        Native::call('rm_pauli_conjugate', Native::tab($t)->ptr(), Native::str($p)->ptr(), $out->ptr());
        return Native::readStr($out);
    }

    /** Return the image of a Pauli string under the inverse of a tableau. */
    public static function conjugateInverse(Tableau $t, PauliString $p): PauliString
    {
        $out = Native::strEmpty($p->n);
        $work = 2 * Native::words($p->n);
        $w = Native::u64([], $work);
        Native::call(
            'rm_pauli_conjugate_inverse',
            Native::tab($t)->ptr(),
            Native::str($p)->ptr(),
            $out->ptr(),
            $w,
            $work,
        );
        return Native::readStr($out);
    }

    /** Return the tableau of the first operation followed by the second. */
    public static function compose(Tableau $first, Tableau $second): Tableau
    {
        $out = Native::tabEmpty($first->n);
        Native::call('rm_pauli_compose', Native::tab($first)->ptr(), Native::tab($second)->ptr(), $out->ptr());
        return Native::readTab($out);
    }

    /** Return the inverse tableau. */
    public static function inverse(Tableau $t): Tableau
    {
        $out = Native::tabEmpty($t->n);
        Native::call('rm_pauli_inverse', Native::tab($t)->ptr(), $out->ptr());
        return Native::readTab($out);
    }

    /**
     * Call a C function with a random source. An exception of the source stops the call and is thrown again.
     *
     * @param callable(): int $source
     */
    private static function withRandom(string $fn, Box $out, callable $source): void
    {
        $failure = null;
        $rng = static function (mixed $ctx) use ($source, &$failure): int {
            try {
                return (int) $source();
            } catch (\Throwable $e) {
                $failure = $e;
                return 0;
            }
        };
        try {
            Native::call($fn, $out->ptr(), $rng, null);
        } catch (PauliException $e) {
            throw $failure ?? $e;
        }
        if ($failure !== null) {
            throw $failure;
        }
    }

    /**
     * Return a random Clifford tableau.
     *
     * @param callable(): int $source gives random 64-bit integers
     */
    public static function randomClifford(int $n, callable $source): Tableau
    {
        $out = Native::tabEmpty($n);
        self::withRandom('rm_pauli_random_clifford', $out, $source);
        return Native::readTab($out);
    }

    /**
     * Return a random Pauli string.
     *
     * @param callable(): int $source gives random 64-bit integers
     */
    public static function randomPauli(int $n, callable $source): PauliString
    {
        $out = Native::strEmpty($n);
        self::withRandom('rm_pauli_random_pauli', $out, $source);
        return Native::readStr($out);
    }

    /**
     * Return a random Pauli string that is not the identity.
     *
     * @param callable(): int $source gives random 64-bit integers
     */
    public static function randomPauliNonidentity(int $n, callable $source): PauliString
    {
        $out = Native::strEmpty($n);
        self::withRandom('rm_pauli_random_pauli_nonidentity', $out, $source);
        return Native::readStr($out);
    }

    /**
     * Return a circuit that builds the tableau from the identity.
     *
     * @return list<Gate>
     */
    public static function synthesize(Tableau $t): array
    {
        $bound = self::synthesisBound($t->n);
        $work = Native::tabEmpty($t->n);
        $g = Native::gates([], $bound);
        $count = Native::sizeT();
        Native::call('rm_pauli_synthesize', Native::tab($t)->ptr(), $work->ptr(), $g, $bound, \FFI::addr($count));
        return Native::readGates($g, (int) $count->cdata);
    }

    private static function parse(string $fn, string $s, ?int $n): PauliString
    {
        $length = strlen($s);
        $words = max(1, Native::words($n ?? $length));
        $out = Native::strEmpty(0, $words);
        if ($n === null) {
            Native::call($fn, $s, $length, $out->ptr(), $words);
        } else {
            Native::call($fn, $s, $length, $n, $out->ptr(), $words);
        }
        return Native::readStr($out);
    }

    /** Parse a Pauli string such as "-XZI". */
    public static function parsePauli(string $s): PauliString
    {
        return self::parse('rm_pauli_parse_pauli', $s, null);
    }

    /** Parse a Pauli string in the sparse form such as "-Y0*X1" for n qubits. */
    public static function parsePauliSparse(string $s, int $n): PauliString
    {
        return self::parse('rm_pauli_parse_pauli_sparse', $s, $n);
    }

    /** Parse a Pauli string whose letters are in reverse order. */
    public static function parsePauliReversed(string $s): PauliString
    {
        return self::parse('rm_pauli_parse_pauli_reversed', $s, null);
    }

    private static function write(string $fn, Box $object, int $start): string
    {
        $capacity = max(16, $start);
        while (true) {
            $buf = Native::ffi()->new("char[$capacity]");
            $len = Native::sizeT();
            try {
                Native::call($fn, $object->ptr(), $buf, $capacity, \FFI::addr($len));
                return \FFI::string($buf, (int) $len->cdata);
            } catch (PauliException $e) {
                if ($e->kind !== ErrorKind::BufferTooSmall || $capacity > (1 << 31)) {
                    throw $e;
                }
                $capacity *= 2;
            }
        }
    }

    /** Write a Pauli string as text, such as "-XZI". */
    public static function writePauli(PauliString $p): string
    {
        return self::write('rm_pauli_write_pauli', Native::str($p), $p->n + 3);
    }

    /** Write a Pauli string in the sparse form, such as "-Y0*X1". */
    public static function writePauliSparse(PauliString $p): string
    {
        return self::write('rm_pauli_write_pauli_sparse', Native::str($p), 8 * $p->n + 16);
    }

    /** Write a Pauli string with the letters in reverse order. */
    public static function writePauliReversed(PauliString $p): string
    {
        return self::write('rm_pauli_write_pauli_reversed', Native::str($p), $p->n + 3);
    }

    /** Parse a tableau from its text form: 2n Pauli strings, separated by commas. */
    public static function parseTableau(string $s): Tableau
    {
        $n = min(max(1, intdiv(substr_count($s, ',') + 1, 2)), self::MAX_QUBITS);
        $bitsLen = 4 * $n * Native::words($n);
        $signsLen = Native::words(2 * $n);
        $out = Native::tab(new Tableau($n, [], []), $bitsLen, $signsLen);
        Native::call('rm_pauli_parse_tableau', $s, strlen($s), $out->ptr(), $bitsLen, $signsLen);
        return Native::readTab($out);
    }

    /** Write a tableau as text. */
    public static function writeTableau(Tableau $t): string
    {
        return self::write('rm_pauli_write_tableau', Native::tab($t), 2 * $t->n * ($t->n + 2) + 3);
    }

    /** Return the kind of an error code (as ErrorKind). */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::tryFrom(Native::ffi()->rm_pauli_error_kind($code)) ?? ErrorKind::UnknownError;
    }

    /** Return the name of the kind of an error code. */
    public static function errorKindName(int $code): string
    {
        return (string) Native::ffi()->rm_pauli_error_kind_name($code);
    }

    /** Return the version of the C library. */
    public static function version(): string
    {
        return (string) Native::ffi()->rm_pauli_version();
    }

    /**
     * Return the inverse of a circuit.
     *
     * @param list<Gate> $gates
     * @return list<Gate>
     */
    public static function invertCircuit(int $n, array $gates): array
    {
        $len = count($gates);
        $out = Native::gates([], $len);
        Native::call('rm_pauli_invert_circuit', $n, Native::gates($gates), $len, $out, $len);
        return Native::readGates($out, $len);
    }

    /**
     * Remove the neighbouring gates that cancel each other.
     *
     * @param list<Gate> $gates
     * @return list<Gate>
     */
    public static function cancelInversePairs(int $n, array $gates): array
    {
        $g = Native::gates($gates);
        $count = Native::sizeT();
        Native::call('rm_pauli_cancel_inverse_pairs', $n, $g, count($gates), \FFI::addr($count));
        return Native::readGates($g, (int) $count->cdata);
    }

    /**
     * @param list<Gate> $gates
     */
    private static function propagate(string $fn, array $gates, PauliString $p): PauliString
    {
        $s = Native::str($p);
        Native::call($fn, Native::gates($gates), count($gates), $s->ptr());
        return Native::readStr($s);
    }

    /**
     * Move a Pauli string forward through a circuit.
     *
     * @param list<Gate> $gates
     */
    public static function propagatePauli(array $gates, PauliString $p): PauliString
    {
        return self::propagate('rm_pauli_propagate_pauli', $gates, $p);
    }

    /**
     * Move a Pauli string back through a circuit.
     *
     * @param list<Gate> $gates
     */
    public static function propagatePauliBack(array $gates, PauliString $p): PauliString
    {
        return self::propagate('rm_pauli_propagate_pauli_back', $gates, $p);
    }

    /** Return a circuit that maps the string to a Z on one qubit, and that qubit. */
    public static function pauliToZCircuit(PauliString $p): ZCircuit
    {
        $bound = self::pauliToZBound($p->n);
        $g = Native::gates([], $bound);
        $count = Native::sizeT();
        $target = Native::sizeT();
        Native::call(
            'rm_pauli_pauli_to_z_circuit',
            Native::str($p)->ptr(),
            $g,
            $bound,
            \FFI::addr($count),
            \FFI::addr($target),
        );
        return new ZCircuit(Native::readGates($g, (int) $count->cdata), (int) $target->cdata);
    }

    /** Return the state of n qubits that all are |0>. */
    public static function zeroState(int $n): Tableau
    {
        $s = Native::tabEmpty($n);
        Native::call('rm_pauli_zero_state', $s->ptr());
        return Native::readTab($s);
    }

    /** Apply one gate to a state. */
    public static function stateApplyGate(Tableau $t, Gate $gate): Tableau
    {
        $s = Native::tab($t);
        $g = Native::gates([$gate]);
        Native::call('rm_pauli_state_apply_gate', $s->ptr(), \FFI::addr($g[0]));
        return Native::readTab($s);
    }

    /**
     * Apply a circuit to a state.
     *
     * @param list<Gate> $gates
     */
    public static function stateApplyCircuit(Tableau $t, array $gates): Tableau
    {
        $s = Native::tab($t);
        Native::call('rm_pauli_state_apply_circuit', $s->ptr(), Native::gates($gates), count($gates));
        return Native::readTab($s);
    }

    private static function measure(string $fn, Tableau $t, mixed $target, bool $randomBit): Measurement
    {
        $s = Native::tab($t);
        $work = self::stateWorkLen($t->n);
        $w = Native::u64([], $work);
        $outcome = Native::int32();
        $random = Native::int32();
        Native::call(
            $fn,
            $s->ptr(),
            $target,
            $randomBit ? 1 : 0,
            $w,
            $work,
            \FFI::addr($outcome),
            \FFI::addr($random),
        );
        return new Measurement($outcome->cdata !== 0, $random->cdata !== 0, Native::readTab($s));
    }

    /** Measure one qubit in the Z basis. $randomBit decides a random outcome. */
    public static function measureZ(Tableau $t, int $qubit, bool $randomBit): Measurement
    {
        return self::measure('rm_pauli_measure_z', $t, $qubit, $randomBit);
    }

    /** Measure a Pauli string. $randomBit decides a random outcome. */
    public static function measurePauli(Tableau $t, PauliString $p, bool $randomBit): Measurement
    {
        return self::measure('rm_pauli_measure_pauli', $t, Native::str($p)->ptr(), $randomBit);
    }

    /** Measure one qubit in the Z basis and set it to |0>. */
    public static function resetZ(Tableau $t, int $qubit, bool $randomBit): Measurement
    {
        return self::measure('rm_pauli_reset_z', $t, $qubit, $randomBit);
    }

    /** Return the expectation of a Pauli string in a state: -1, 0 or 1. */
    public static function expectation(Tableau $t, PauliString $p): int
    {
        $work = self::stateWorkLen($t->n);
        $out = Native::int32();
        Native::call(
            'rm_pauli_expectation',
            Native::tab($t)->ptr(),
            Native::str($p)->ptr(),
            Native::u64([], $work),
            $work,
            \FFI::addr($out),
        );
        return (int) $out->cdata;
    }

    /**
     * Return the canonical stabilizer rows and the signs of a state.
     *
     * @return array{list<int>, list<int>}
     */
    public static function stabilizerCanonicalForm(Tableau $t): array
    {
        $rowsLen = self::canonicalRowsLen($t->n);
        $signsLen = Native::words($t->n);
        $rows = Native::u64([], $rowsLen);
        $signs = Native::u64([], $signsLen);
        Native::call('rm_pauli_stabilizer_canonical_form', Native::tab($t)->ptr(), $rows, $rowsLen, $signs, $signsLen);
        return [Native::readU64($rows, $rowsLen), Native::readU64($signs, $signsLen)];
    }

    /** Tell whether two states have the same stabilizer group. */
    public static function statesEqual(Tableau $a, Tableau $b): bool
    {
        $work = self::stateWorkLen($a->n);
        $out = Native::int32();
        Native::call(
            'rm_pauli_states_equal',
            Native::tab($a)->ptr(),
            Native::tab($b)->ptr(),
            Native::u64([], $work),
            $work,
            \FFI::addr($out),
        );
        return $out->cdata !== 0;
    }
}
