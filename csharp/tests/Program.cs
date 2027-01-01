using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Rounding;

namespace RiceMath.Rounding.Tests;

internal static class Program
{
    private static void Check(bool ok, string what)
    {
        if (!ok)
        {
            throw new InvalidOperationException("FAIL: " + what);
        }
    }

    private static string FindRoot()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_rounding.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("repository root not found");
    }

    private static int Main(string[] args)
    {
        try
        {
            if (args.Length == 1 && args[0] == "--loader-missing")
            {
                return LoaderMissing();
            }

            string root = FindRoot();
            Stopwatch clock = Stopwatch.StartNew();
            Coverage(root);
            if (args.Length == 1 && args[0] == "--coverage-only")
            {
                Console.WriteLine("C# PASS: coverage");
                return 0;
            }

            string[] rows = File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "values.tsv"));
            foreach (string row in rows.Skip(2))
            {
                Replay(row);
            }

            Errors();
            Threads(rows);
            LoaderChild();
            Check(clock.Elapsed < TimeSpan.FromMinutes(1), "tests exceeded one minute");
            Console.WriteLine($"C# PASS: coverage, {rows.Length - 2} fixtures, errors, 4 threads, loader");
            return 0;
        }
        catch (Exception e)
        {
            Console.Error.WriteLine(e);
            return 1;
        }
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_rounding.h"));
        string page = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        CheckCoverage(header, page);
        foreach (string entry in new[] { "rm_rounding_round_to_multiple_ratio", "rm_rounding_round_to_multiple_i64",
            "rm_rounding_round_decimals_batch", "rm_rounding_round_significant_batch", "rm_rounding_round_to_multiple_batch", "RoundToMultiple(" })
        {
            bool rejected = false;
            try
            {
                CheckCoverage(header, page.Replace(entry, "missing", StringComparison.Ordinal));
            }
            catch (InvalidOperationException)
            {
                rejected = true;
            }

            Check(rejected, "missing coverage entry must fail: " + entry);
        }
    }

    private static void CheckCoverage(string header, string page)
    {
        MatchCollection found = Regex.Matches(header, @"int32_t rm_rounding_(\w+)\(");
        Check(found.Count > 0, "empty header coverage");
        foreach (Match m in found)
        {
            string export = m.Groups[1].Value;
            bool single = export.EndsWith("_f32", StringComparison.Ordinal);
            string name = Pascal(single ? export[..^4] : export);
            Type floating = single ? typeof(float) : typeof(double);
            bool has = typeof(Rounding).GetMethods(BindingFlags.Public | BindingFlags.Static)
                .Any(x => x.Name == name && (name == "DivideRounded" || x.GetParameters()[0].ParameterType == floating));
            if (!has)
            {
                Check(page.Contains("Unsupported: `rm_rounding_" + export + "`: ", StringComparison.Ordinal), "coverage " + export);
                continue;
            }

            Check(page.Contains("`" + name + "(", StringComparison.Ordinal), "page lists " + name);
        }

        Check(page.Contains("<!-- user-page -->", StringComparison.Ordinal) && page.Contains("## Errors", StringComparison.Ordinal)
            && page.Contains("## Release notes", StringComparison.Ordinal), "page sections");
    }

    private static double Number(string t) => t switch
    {
        "nan" => double.NaN,
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(t, CultureInfo.InvariantCulture),
    };

    private static RoundingMode Mode(string t) => Enum.Parse<RoundingMode>(t.Replace("_", string.Empty), true);

    private static Reading Read(string t) => Enum.Parse<Reading>(t, true);

    private static object Call(string function, string[] a)
    {
        if (function == "divide_rounded")
        {
            return Rounding.DivideRounded(long.Parse(a[0], CultureInfo.InvariantCulture), long.Parse(a[1], CultureInfo.InvariantCulture), Mode(a[2]));
        }

        if (function.StartsWith("format_", StringComparison.Ordinal))
        {
            long d = long.Parse(a[1], CultureInfo.InvariantCulture);
            return function == "format_fixed"
                ? Rounding.WriteFixed(Number(a[0]), d, Mode(a[2]), Read(a[3]))
                : Rounding.WriteScientific(Number(a[0]), d, Mode(a[2]), Read(a[3]));
        }

        bool single = a[0] == "f32";
        double x = Number(a[1]);
        RoundingMode m = Mode(a[3]);
        Reading r = Read(a[4]);
        if (single)
        {
            return function switch
            {
                "round_decimals" => Rounding.RoundDecimals((float)x, int.Parse(a[2], CultureInfo.InvariantCulture), m, r),
                "round_significant" => Rounding.RoundSignificant((float)x, long.Parse(a[2], CultureInfo.InvariantCulture), m, r),
                "round_to_multiple" => Rounding.RoundToMultiple((float)x, (float)Number(a[2]), m, r),
                _ => throw new InvalidOperationException(function),
            };
        }

        return function switch
        {
            "round_decimals" => Rounding.RoundDecimals(x, int.Parse(a[2], CultureInfo.InvariantCulture), m, r),
            "round_significant" => Rounding.RoundSignificant(x, long.Parse(a[2], CultureInfo.InvariantCulture), m, r),
            "round_to_multiple" => Rounding.RoundToMultiple(x, Number(a[2]), m, r),
            _ => throw new InvalidOperationException(function),
        };
    }

    private static void Replay(string row)
    {
        if (row.Length == 0)
        {
            return;
        }

        string[] cols = row.Split('\t');
        object actual;
        try
        {
            actual = Call(cols[0], cols[1].Split(';'));
        }
        catch (RoundingException e)
        {
            Check(string.Equals(e.Kind.ToString(), cols[2], StringComparison.OrdinalIgnoreCase)
                && e.Argument.Length > 0 && e.Reason.Length > 0, row + ": " + e.Message);
            return;
        }

        Check(cols[2].Length == 0, "missing error: " + row);
        switch (actual)
        {
            case float f:
                Check(BitConverter.SingleToInt32Bits(f) == BitConverter.SingleToInt32Bits((float)Number(cols[3])), row);
                break;
            case double d:
                Check(BitConverter.DoubleToInt64Bits(d) == BitConverter.DoubleToInt64Bits(Number(cols[3])), row);
                break;
            default:
                Check(Convert.ToString(actual, CultureInfo.InvariantCulture) == cols[3], row + ": " + actual);
                break;
        }
    }

    private static void Errors()
    {
        RoundingException e = Assert(() => Rounding.DivideRounded(1, 0, RoundingMode.HalfEven));
        Check(e.Kind == RoundingErrorKind.Input && e.Argument == "b" && e.Reason.Length > 0 && e.Message.Contains("Input", StringComparison.Ordinal), "error detail");
        e = Assert(() => Rounding.DivideRounded(long.MinValue, -1, RoundingMode.HalfEven));
        Check(e.Kind == RoundingErrorKind.Overflow, "overflow kind");
        Check(Rounding.DivideRounded(5, 2, RoundingMode.HalfEven) == 2, "recovery after error");
        Check(Rounding.RoundSignificant(1.25, uint.MaxValue, RoundingMode.HalfEven, Reading.Exact) == 1.25, "uint maximum");
        foreach (long bad in new[] { -1L, 0x1_0000_0000L })
        {
            e = Assert(() => Rounding.RoundSignificant(1.25, bad, RoundingMode.HalfEven, Reading.Exact));
            Check(e.Kind == RoundingErrorKind.Input && e.Argument == "figures", "unsigned range");
        }

        e = Assert(() => Rounding.RoundDecimals(double.NaN, 2, RoundingMode.HalfEven, Reading.Exact));
        Check(e.Kind == RoundingErrorKind.Input, "nan rejected");
        e = Assert(() => Rounding.RoundDecimals(1.5, 2, (RoundingMode)99, Reading.Exact));
        Check(e.Kind == RoundingErrorKind.Input, "bad mode rejected");
        Check(Rounding.WriteFixed(2.675, 2, RoundingMode.HalfUp, Reading.Shortest) == "2.68", "fixed text");
        Check(Rounding.WriteScientific(1234.0f, 2, RoundingMode.HalfEven, Reading.Exact) == "1.23e3", "scientific text");
    }

    private static RoundingException Assert(Action action)
    {
        try
        {
            action();
        }
        catch (RoundingException e)
        {
            return e;
        }

        throw new InvalidOperationException("FAIL: missing error");
    }

    private static void Threads(string[] rows)
    {
        int step = Math.Max(1, rows.Length / 400);
        Task[] work = Enumerable.Range(0, 4).Select(_ => Task.Run(() =>
        {
            for (int i = 2; i < rows.Length; i += step)
            {
                Replay(rows[i]);
            }
        })).ToArray();
        Task.WaitAll(work);
    }

    private static int LoaderMissing()
    {
        try
        {
            Rounding.DivideRounded(1, 1, RoundingMode.Up);
        }
        catch (DllNotFoundException e)
        {
            bool ok = e.Message.Contains("RICEMATH_ROUNDING_LIB", StringComparison.Ordinal)
                && e.Message.Contains("ricemath_rounding_capi", StringComparison.Ordinal);
            return ok ? 0 : 3;
        }

        return 2;
    }

    private static void LoaderChild()
    {
        string dll = typeof(Program).Assembly.Location;
        ProcessStartInfo info = new(Environment.ProcessPath!) { RedirectStandardError = true };
        if (!string.Equals(Path.GetFileNameWithoutExtension(Environment.ProcessPath), "dotnet", StringComparison.Ordinal))
        {
            info.ArgumentList.Add("--loader-missing");
        }
        else
        {
            info.ArgumentList.Add(dll);
            info.ArgumentList.Add("--loader-missing");
        }

        info.Environment["RICEMATH_ROUNDING_LIB"] = Path.Combine(Path.GetTempPath(), "missing-ricemath-rounding-lib");
        using Process p = Process.Start(info)!;
        p.StandardError.ReadToEnd();
        p.WaitForExit();
        Check(p.ExitCode == 0, "loader message names the variable and the file, exit " + p.ExitCode);
    }
}
