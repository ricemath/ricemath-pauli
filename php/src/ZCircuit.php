<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** A circuit that maps a Pauli string to a Z on the target qubit. */
final readonly class ZCircuit
{
    public function __construct(public array $gates, public int $target)
    {
    }
}
