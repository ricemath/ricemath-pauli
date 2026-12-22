package com.ricemath.pauli;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/** An error from the library. It holds the error kind and the fields of the C error detail. */
public final class PauliException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Serialized field. */
    private final ErrorKind kind;
    /** Serialized field. */
    private final int argumentPosition;
    /** Serialized field. */
    private final String field;
    /** Serialized field. */
    private final String reason;
    /** Serialized field. */
    private final transient OptionalLong expected;
    /** Serialized field. */
    private final transient OptionalLong found;
    /** Serialized field. */
    private final transient OptionalLong index;
    /** Serialized field. */
    private final transient OptionalDouble expectedValue;
    /** Serialized field. */
    private final transient OptionalDouble foundValue;

    PauliException(ErrorKind kind, int argumentPosition, String field, String reason, OptionalLong expected,
            OptionalLong found, OptionalLong index, OptionalDouble expectedValue, OptionalDouble foundValue) {
        super(kind.name().toLowerCase(java.util.Locale.ROOT) + (field.isEmpty() ? "" : " in " + field)
                + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.argumentPosition = argumentPosition;
        this.field = field;
        this.reason = reason;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the position of the argument that caused the error.
     *
     * @return the position, or -1 when none is named
     */
    public int argumentPosition() {
        return argumentPosition;
    }

    /**
     * Returns the name of the field or argument.
     *
     * @return the name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason text from the library.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Returns the expected whole number.
     *
     * @return the number when the library sets it
     */
    public OptionalLong expected() {
        return expected;
    }

    /**
     * Returns the found whole number.
     *
     * @return the number when the library sets it
     */
    public OptionalLong found() {
        return found;
    }

    /**
     * Returns the index of the item that caused the error.
     *
     * @return the index when the library sets it
     */
    public OptionalLong index() {
        return index;
    }

    /**
     * Returns the expected real number.
     *
     * @return the number when the library sets it
     */
    public OptionalDouble expectedValue() {
        return expectedValue;
    }

    /**
     * Returns the found real number.
     *
     * @return the number when the library sets it
     */
    public OptionalDouble foundValue() {
        return foundValue;
    }
}
