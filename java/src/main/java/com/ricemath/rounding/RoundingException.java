package com.ricemath.rounding;

/** A C library error, including its argument and rule.
 * For example, division by zero has kind {@link Kind#INPUT} and argument {@code b}.
 */
public final class RoundingException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error kinds of the C API. */
    public enum Kind {
        /** Invalid input. */ INPUT,
        /** Short output buffer. */ LENGTH,
        /** Result does not fit. */ OVERFLOW,
        /** Required pointer is null. */ NULL,
        /** Internal library or binding failure. */ INTERNAL
    }

    /** C error kind.
     * @serial C error kind.
     */
    private final Kind kind;
    /** C argument or function name.
     * @serial C argument or function name.
     */
    private final String argument;
    /** C error reason.
     * @serial C error reason.
     */
    private final String reason;

    RoundingException(Kind kind, String argument, String reason) {
        super(kind + ": " + argument + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }

    /** Return the error kind. For division by zero this is {@code INPUT}.
     * @return the kind
     */
    public Kind kind() { return kind; }

    /** Return the C detail argument or function name. For division by zero this is {@code b}.
     * @return the argument name
     */
    public String argument() { return argument; }

    /** Return the C detail reason. For example, it explains a zero divisor.
     * @return the reason
     */
    public String reason() { return reason; }
}
