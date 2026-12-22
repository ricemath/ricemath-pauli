package com.ricemath.pauli;

/** The kind of an error that the C library reports. */
public enum ErrorKind {
    /** A number is out of range, or storage overlaps. */
    INVALID_INPUT,
    /** A length does not match the size that it must have. */
    SIZE_MISMATCH,
    /** A tableau does not obey the symplectic rule. */
    NOT_SYMPLECTIC,
    /** A text could not be parsed. */
    PARSE,
    /** An output buffer is too small. */
    BUFFER_TOO_SMALL,
    /** A required pointer was null. */
    NULL_POINTER,
    /** The library caught an internal panic. */
    PANIC,
    /** The library reported a kind that this binding does not know. */
    UNKNOWN_ERROR;

    static ErrorKind ofCode(int code) {
        int kind = code & 255;
        return kind >= 1 && kind <= 8 ? values()[kind - 1] : UNKNOWN_ERROR;
    }
}
