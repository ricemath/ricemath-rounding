using System.Text;

namespace RiceMath.Rounding;

/// <summary>The rule that decides a tie or the direction of a result.</summary>
public enum RoundingMode
{
    /// <summary>Nearest; ties go to the even result.</summary>
    HalfEven = 0,

    /// <summary>Nearest; ties go away from zero.</summary>
    HalfUp = 1,

    /// <summary>Nearest; ties go toward zero.</summary>
    HalfDown = 2,

    /// <summary>Away from zero.</summary>
    Up = 3,

    /// <summary>Toward zero.</summary>
    Down = 4,

    /// <summary>Toward positive infinity.</summary>
    Ceiling = 5,

    /// <summary>Toward negative infinity.</summary>
    Floor = 6,
}

/// <summary>How the library reads a binary float.</summary>
public enum Reading
{
    /// <summary>Use the exact binary value.</summary>
    Exact = 0,

    /// <summary>Use the shortest decimal text that gives the same float.</summary>
    Shortest = 1,
}

/// <summary>Rounding functions over the RiceMath C library. All methods are thread safe.</summary>
public static class Rounding
{
    static Rounding() => NativeLoader.Install();

    private static unsafe string Text(Detail detail, bool argument)
    {
        byte* start = argument ? detail.Argument : detail.Reason;
        int max = argument ? 32 : 80;
        int length = 0;
        while (length < max && start[length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(start, length);
    }

    private static void Check(int status, Detail detail)
    {
        if (status == 0)
        {
            return;
        }

        RoundingErrorKind kind = status is >= 1 and <= 5 ? (RoundingErrorKind)status : RoundingErrorKind.Internal;
        throw new RoundingException(kind, Text(detail, true), Text(detail, false));
    }

    private static uint Count(long value, string name)
    {
        if (value is < 0 or > uint.MaxValue)
        {
            throw new RoundingException(RoundingErrorKind.Input, name, "The count is outside the range 0 to 4294967295.");
        }

        return (uint)value;
    }

    /// <summary>Rounds <paramref name="x"/> to a count of decimal places. A negative count selects tens, hundreds and so on.</summary>
    /// <param name="x">A finite number.</param>
    /// <param name="decimals">Places, from -1100 to 1100.</param>
    /// <param name="mode">The rounding rule.</param>
    /// <param name="reading">How to read the float.</param>
    /// <returns>The rounded number, in the units of <paramref name="x"/>.</returns>
    public static double RoundDecimals(double x, int decimals, RoundingMode mode, Reading reading)
    {
        Detail info = default;
        Check(Native.RoundDecimals(x, decimals, (int)mode, (int)reading, out double result, ref info), info);
        return result;
    }

    /// <inheritdoc cref="RoundDecimals(double,int,RoundingMode,Reading)"/>
    public static float RoundDecimals(float x, int decimals, RoundingMode mode, Reading reading)
    {
        Detail info = default;
        Check(Native.RoundDecimalsF32(x, decimals, (int)mode, (int)reading, out float result, ref info), info);
        return result;
    }

    /// <summary>Rounds <paramref name="x"/> to a count of significant digits.</summary>
    /// <param name="x">A finite number.</param>
    /// <param name="figures">Digits, from 1 to 4294967295.</param>
    /// <param name="mode">The rounding rule.</param>
    /// <param name="reading">How to read the float.</param>
    /// <returns>The rounded number, in the units of <paramref name="x"/>.</returns>
    public static double RoundSignificant(double x, long figures, RoundingMode mode, Reading reading)
    {
        Detail info = default;
        Check(Native.RoundSignificant(x, Count(figures, "figures"), (int)mode, (int)reading, out double result, ref info), info);
        return result;
    }

    /// <inheritdoc cref="RoundSignificant(double,long,RoundingMode,Reading)"/>
    public static float RoundSignificant(float x, long figures, RoundingMode mode, Reading reading)
    {
        Detail info = default;
        Check(Native.RoundSignificantF32(x, Count(figures, "figures"), (int)mode, (int)reading, out float result, ref info), info);
        return result;
    }

    /// <summary>Rounds <paramref name="x"/> to a multiple of <paramref name="step"/>.</summary>
    /// <param name="x">A finite number.</param>
    /// <param name="step">A finite positive step, in the units of <paramref name="x"/>.</param>
    /// <param name="mode">The rounding rule.</param>
    /// <param name="reading">How to read the float.</param>
    /// <returns>The rounded number, in the units of <paramref name="x"/>.</returns>
    public static double RoundToMultiple(double x, double step, RoundingMode mode, Reading reading)
    {
        Detail info = default;
        Check(Native.RoundToMultiple(x, step, (int)mode, (int)reading, out double result, ref info), info);
        return result;
    }

    /// <inheritdoc cref="RoundToMultiple(double,double,RoundingMode,Reading)"/>
    public static float RoundToMultiple(float x, float step, RoundingMode mode, Reading reading)
    {
        Detail info = default;
        Check(Native.RoundToMultipleF32(x, step, (int)mode, (int)reading, out float result, ref info), info);
        return result;
    }

    /// <summary>Divides <paramref name="a"/> by <paramref name="b"/> and rounds the quotient to a whole number.</summary>
    /// <param name="a">The dividend.</param>
    /// <param name="b">The divisor. It must not be zero.</param>
    /// <param name="mode">The rounding rule.</param>
    /// <returns>The rounded quotient.</returns>
    public static long DivideRounded(long a, long b, RoundingMode mode)
    {
        Detail info = default;
        Check(Native.DivideRounded(a, b, (int)mode, out long result, ref info), info);
        return result;
    }

    private delegate int Writer(byte[]? buffer, out nuint needed, ref Detail info);

    private static unsafe string Run(Writer writer)
    {
        Detail info = default;
        Check(writer(null, out nuint needed, ref info), info);
        byte[] buffer = new byte[checked((int)needed)];
        Check(writer(buffer, out needed, ref info), info);
        return Encoding.ASCII.GetString(buffer, 0, (int)needed);
    }

    private static unsafe int Call(byte[]? buffer, out nuint needed, ref Detail info, Func<nint, nuint, int> unused)
    {
        _ = buffer;
        _ = unused;
        needed = 0;
        _ = info;
        return 0;
    }

    /// <summary>Writes a number as fixed decimal text with a count of places after the point.</summary>
    /// <param name="x">A finite number.</param>
    /// <param name="decimals">Places, from 0 to 1100.</param>
    /// <param name="mode">The rounding rule.</param>
    /// <param name="reading">How to read the float.</param>
    /// <returns>The text. Trailing zeros stay.</returns>
    public static string WriteFixed(double x, long decimals, RoundingMode mode, Reading reading)
    {
        uint d = Count(decimals, "decimals");
        return Run((byte[]? b, out nuint n, ref Detail i) =>
        {
            fixed (byte* p = b)
            {
                return Native.WriteFixed(x, d, (int)mode, (int)reading, p, (nuint)(b?.Length ?? 0), out n, ref i);
            }
        });
    }

    /// <inheritdoc cref="WriteFixed(double,long,RoundingMode,Reading)"/>
    public static string WriteFixed(float x, long decimals, RoundingMode mode, Reading reading)
    {
        uint d = Count(decimals, "decimals");
        return Run((byte[]? b, out nuint n, ref Detail i) =>
        {
            fixed (byte* p = b)
            {
                return Native.WriteFixedF32(x, d, (int)mode, (int)reading, p, (nuint)(b?.Length ?? 0), out n, ref i);
            }
        });
    }

    /// <summary>Writes a number in scientific notation, such as <c>1.23e3</c>.</summary>
    /// <param name="x">A finite number.</param>
    /// <param name="decimals">Places after the first digit, from 0 to 1100.</param>
    /// <param name="mode">The rounding rule.</param>
    /// <param name="reading">How to read the float.</param>
    /// <returns>The text. The exponent follows <c>e</c>, with no plus sign.</returns>
    public static string WriteScientific(double x, long decimals, RoundingMode mode, Reading reading)
    {
        uint d = Count(decimals, "decimals");
        return Run((byte[]? b, out nuint n, ref Detail i) =>
        {
            fixed (byte* p = b)
            {
                return Native.WriteScientific(x, d, (int)mode, (int)reading, p, (nuint)(b?.Length ?? 0), out n, ref i);
            }
        });
    }

    /// <inheritdoc cref="WriteScientific(double,long,RoundingMode,Reading)"/>
    public static string WriteScientific(float x, long decimals, RoundingMode mode, Reading reading)
    {
        uint d = Count(decimals, "decimals");
        return Run((byte[]? b, out nuint n, ref Detail i) =>
        {
            fixed (byte* p = b)
            {
                return Native.WriteScientificF32(x, d, (int)mode, (int)reading, p, (nuint)(b?.Length ?? 0), out n, ref i);
            }
        });
    }
}
