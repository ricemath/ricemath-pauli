<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** One gate: the kind (a GATE_ constant of Pauli) and one or two qubits. */
final readonly class Gate
{
    public function __construct(public int $kind, public int $a = 0, public int $b = 0)
    {
    }
}
