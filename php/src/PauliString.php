<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** A Pauli string: qubits, X words, Z words and phase (0 to 3, for +1, +i, -1, -i). */
final readonly class PauliString
{
    public function __construct(public int $n, public array $x, public array $z, public int $phase)
    {
    }

    /** Return the text form, such as "-XZI". */
    public function __toString(): string
    {
        return Pauli::writePauli($this);
    }
}
