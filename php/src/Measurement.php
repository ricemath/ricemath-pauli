<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** The result of a measurement: the outcome, whether it was random, and the new state. */
final readonly class Measurement
{
    public function __construct(public bool $outcome, public bool $random, public Tableau $state)
    {
    }
}
