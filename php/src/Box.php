<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** Native memory of one call: a C object and the arrays that it points to. Internal. */
final class Box
{
    /** @param list<\FFI\CData> $keep the arrays that the object points to */
    public function __construct(public readonly \FFI\CData $obj, public readonly array $keep)
    {
    }

    /** Return a pointer to the object. */
    public function ptr(): \FFI\CData
    {
        return \FFI::addr($this->obj);
    }
}
