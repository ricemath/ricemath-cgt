package com.ricemath.cgt;

import java.lang.foreign.MemorySegment;

/** An unchecked C library failure with a copied, caller-owned error detail. */
public final class CgtException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The categories of C status codes. */
    public enum Kind {
        /** Success. */
        OK,
        /** Invalid argument. */
        INVALID_INPUT,
        /** No representable result. */
        NO_VALUE,
        /** Missing C pointer. */
        NULL_POINTER,
        /** A native panic was caught. */
        PANIC,
        /** Unrecognised error. */
        UNKNOWN_ERROR;
        static Kind fromCode(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }
    /** Copied error detail. */
    private final Kind kind;
    /** Copied error detail. */
    private final int code;
    /** Copied error detail. */
    private final int set;
    /** Copied error detail. */
    private final long expected;
    /** Copied error detail. */
    private final long found;
    /** Copied error detail. */
    private final long index;
    /** Copied error detail. */
    private final double expectedValue;
    /** Copied error detail. */
    private final double foundValue;
    /** Copied error detail. */
    private final String field;
    /** Copied error detail. */
    private final String reason;

    CgtException(int status, MemorySegment memory) {
        super(Kind.fromCode(status) + " field=" + Native.textField(memory, 48, 32)
            + ": " + Native.textField(memory, 80, 128));
        kind = Kind.fromCode(status);
        code = memory.get(Native.U32, 0);
        set = memory.get(Native.U32, 4);
        expected = memory.get(Native.U64, 8);
        found = memory.get(Native.U64, 16);
        index = memory.get(Native.U64, 24);
        expectedValue = memory.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 32);
        foundValue = memory.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 40);
        field = Native.textField(memory, 48, 32);
        reason = Native.textField(memory, 80, 128);
    }

    /** Error category.
     * @return category */
    public Kind kind() { return kind; }
    /** The encoded C status, for diagnostics.
     * @return code */
    public int code() { return code; }
    /** Bit flags for valid numeric detail fields.
     * @return set */
    public int set() { return set; }
    /** Expected count, valid when set bit 1 is present.
     * @return expected */
    public long expected() { return expected; }
    /** Found count, valid when set bit 2 is present.
     * @return found */
    public long found() { return found; }
    /** Element index, valid when set bit 4 is present.
     * @return index */
    public long index() { return index; }
    /** Expected value, valid when set bit 8 is present.
     * @return expectedValue */
    public double expectedValue() { return expectedValue; }
    /** Found value, valid when set bit 16 is present.
     * @return foundValue */
    public double foundValue() { return foundValue; }
    /** Core field name.
     * @return field */
    public String field() { return field; }
    /** Reason for the error.
     * @return reason */
    public String reason() { return reason; }
}
