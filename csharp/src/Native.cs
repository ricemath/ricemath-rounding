using System.Runtime.InteropServices;

namespace RiceMath.Rounding;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Kind;
    public fixed byte Argument[32];
    public fixed byte Reason[80];
}

internal static unsafe partial class Native
{
    private const string Lib = NativeLoader.LibraryName;

    [LibraryImport(Lib, EntryPoint = "rm_rounding_round_decimals")]
    internal static partial int RoundDecimals(double x, int decimals, int mode, int reading, out double result, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_round_decimals_f32")]
    internal static partial int RoundDecimalsF32(float x, int decimals, int mode, int reading, out float result, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_round_significant")]
    internal static partial int RoundSignificant(double x, uint figures, int mode, int reading, out double result, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_round_significant_f32")]
    internal static partial int RoundSignificantF32(float x, uint figures, int mode, int reading, out float result, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_round_to_multiple")]
    internal static partial int RoundToMultiple(double x, double step, int mode, int reading, out double result, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_round_to_multiple_f32")]
    internal static partial int RoundToMultipleF32(float x, float step, int mode, int reading, out float result, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_write_fixed")]
    internal static partial int WriteFixed(double x, uint decimals, int mode, int reading, byte* output, nuint capacity, out nuint needed, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_write_fixed_f32")]
    internal static partial int WriteFixedF32(float x, uint decimals, int mode, int reading, byte* output, nuint capacity, out nuint needed, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_write_scientific")]
    internal static partial int WriteScientific(double x, uint decimals, int mode, int reading, byte* output, nuint capacity, out nuint needed, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_write_scientific_f32")]
    internal static partial int WriteScientificF32(float x, uint decimals, int mode, int reading, byte* output, nuint capacity, out nuint needed, ref Detail info);

    [LibraryImport(Lib, EntryPoint = "rm_rounding_divide_rounded")]
    internal static partial int DivideRounded(long a, long b, int mode, out long result, ref Detail info);
}
