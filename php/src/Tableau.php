<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** A Clifford tableau or a stabilizer state: qubits, bit words and sign words. */
final readonly class Tableau
{
    public function __construct(public int $n, public array $bits, public array $signs)
    {
    }

    /** Return the text form: 2n Pauli strings, separated by commas. */
    public function __toString(): string
    {
        return Pauli::writeTableau($this);
    }
}
