<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** The error of a call. It has the fields of the C error detail. A field that the library did not set is null. */
final class PauliException extends \RuntimeException
{
    public function __construct(
        string $message,
        public readonly ErrorKind $kind,
        public readonly int $statusCode = 0,
        public readonly ?int $argumentPosition = null,
        public readonly ?string $field = null,
        public readonly ?string $reason = null,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message);
    }
}
