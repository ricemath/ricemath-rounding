using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Rounding;

internal static class NativeLoader
{
    internal const string LibraryName = "ricemath_rounding_capi";
    internal const string Variable = "RICEMATH_ROUNDING_LIB";
    private static int installed;

    internal static string FileName =>
        OperatingSystem.IsWindows() ? LibraryName + ".dll"
        : OperatingSystem.IsMacOS() ? "lib" + LibraryName + ".dylib"
        : "lib" + LibraryName + ".so";

    internal static void Install()
    {
        if (Interlocked.Exchange(ref installed, 1) == 0)
        {
            NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
        }
    }

    private static string PackageDirectory()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.OSArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return Path.Combine(AppContext.BaseDirectory, "runtimes", os + "-" + arch, "native");
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }

        string? given = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(given))
        {
            if (NativeLibrary.TryLoad(given, out IntPtr handle))
            {
                return handle;
            }

            throw Missing($"The file named by {Variable} ({given}) did not load.");
        }

        string packaged = Path.Combine(PackageDirectory(), FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr own))
        {
            return own;
        }

        if (NativeLibrary.TryLoad(LibraryName, assembly, path, out IntPtr found))
        {
            return found;
        }

        return NativeLibrary.TryLoad(FileName, assembly, path, out found) ? found : throw Missing("No library was found.");
    }

    private static DllNotFoundException Missing(string why) =>
        new($"{why} Set the environment variable {Variable} to the path of {FileName}, "
            + $"or put {FileName} in the system library search path.");
}
