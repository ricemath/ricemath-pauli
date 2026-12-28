<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** The kind of an error. The values 1 to 8 are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case SizeMismatch = 2;
    case NotSymplectic = 3;
    case Parse = 4;
    case BufferTooSmall = 5;
    case NullPointer = 6;
    case Panic = 7;
    case UnknownError = 8;
    /** The C library file was not found or did not load. */
    case LibraryNotFound = 100;
}
