namespace RiceMath.Rounding;

/// <summary>The kind of error that the C library reports.</summary>
public enum RoundingErrorKind
{
    /// <summary>Invalid mode, reading, float, precision, step or divisor.</summary>
    Input = 1,

    /// <summary>The text buffer is too short.</summary>
    Length = 2,

    /// <summary>The rounded result does not fit.</summary>
    Overflow = 3,

    /// <summary>A required pointer is null.</summary>
    Null = 4,

    /// <summary>An internal error of the library.</summary>
    Internal = 5,
}

/// <summary>Raised when the C library rejects a call. It carries the fields of the C error detail.</summary>
public sealed class RoundingException : Exception
{
    /// <summary>Creates the exception.</summary>
    /// <param name="kind">The error kind.</param>
    /// <param name="argument">The name of the bad argument, or of the function that overflowed.</param>
    /// <param name="reason">The reason text of the C library.</param>
    public RoundingException(RoundingErrorKind kind, string argument, string reason)
        : base($"{kind}: {argument}: {reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
    }

    /// <summary>The error kind.</summary>
    public RoundingErrorKind Kind { get; }

    /// <summary>The name of the bad argument, or of the function that overflowed.</summary>
    public string Argument { get; }

    /// <summary>The reason text of the C library.</summary>
    public string Reason { get; }
}
