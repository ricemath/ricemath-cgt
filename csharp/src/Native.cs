using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Cgt;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    public int code;
    public uint set;
    public ulong expected;
    public ulong found;
    public ulong index;
    public double expected_value;
    public double found_value;
    public fixed byte field[32];
    public fixed byte reason[128];
}

[StructLayout(LayoutKind.Sequential)] internal struct NPair { public int found; public ulong a; public ulong b; }
[StructLayout(LayoutKind.Sequential)] internal struct NMove { public int found; public nuint heap; public ulong size; }
[StructLayout(LayoutKind.Sequential)] internal struct NPeriod { public int found; public nuint start; public nuint period; }
[StructLayout(LayoutKind.Sequential)] internal struct NOptions { public int has_left; public int has_right; public Dyadic left; public Dyadic right; }
[InlineArray(64)] internal struct Wall { public Dyadic first; }
[StructLayout(LayoutKind.Sequential)]
internal struct NThermo { public Dyadic mast; public Dyadic temperature; public nuint left_len; public nuint right_len; public Wall left; public Wall right; }

internal static partial class Native
{
    internal const string Lib = "ricemath_cgt_capi";

    static Native() => NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);

    internal static string ExpectedFileName =>
        OperatingSystem.IsWindows() ? "ricemath_cgt_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_cgt_capi.dylib" : "libricemath_cgt_capi.so";

    internal static string NotFoundMessage =>
        $"The C library was not found. Set the environment variable RICEMATH_CGT_LIB to the full path of {ExpectedFileName}.";

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib) return 0;
        if (TryLoad(Environment.GetEnvironmentVariable("RICEMATH_CGT_LIB"), assembly, path, out var handle)) return handle;
        throw new DllNotFoundException(NotFoundMessage);
    }

    /// <summary>Env file first, then the library of the package, then the system search.</summary>
    internal static bool TryLoad(string? envValue, Assembly assembly, DllImportSearchPath? path, out nint handle)
    {
        handle = 0;
        if (!string.IsNullOrEmpty(envValue) && NativeLibrary.TryLoad(envValue, out handle)) return true;
        var rid = RuntimeInformation.RuntimeIdentifier;
        foreach (var dir in new[] { AppContext.BaseDirectory, Path.GetDirectoryName(assembly.Location) ?? "." })
        {
            var candidate = Path.Combine(dir, "runtimes", rid, "native", ExpectedFileName);
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out handle)) return true;
        }
        return NativeLibrary.TryLoad(Lib, assembly, path, out handle);
    }

    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_product(ulong a, ulong b, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_square(ulong a, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_power(ulong a, ulong e, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_inverse(ulong a, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_sqrt(ulong a, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_trace(ulong a, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_order(ulong a, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_wythoff_pair(ulong k, out NPair o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_is_wythoff_p_position(ulong a, ulong b, out int o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_wythoff_winning_move(ulong a, ulong b, out NPair o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_birthday(in Dyadic x, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_winning_move(in ulong h, nuint n, out NMove o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_misere_nim_is_p_position(in ulong h, nuint n, out int o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_moore_nim_is_p_position(in ulong h, nuint n, uint k, out int o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_subtraction_grundy(in uint s, nuint n, ref uint o, nuint on, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_subtraction_period(in uint s, nuint n, out NPeriod o, ref NativeDetail d);
    [LibraryImport(Lib, StringMarshalling = StringMarshalling.Utf8)] internal static partial int rm_cgt_octal_grundy(string code, ref uint o, nuint on, ref NativeDetail d);
    [LibraryImport(Lib, StringMarshalling = StringMarshalling.Utf8)] internal static partial int rm_cgt_octal_period(string code, ref uint o, nuint on, out NPeriod p, ref NativeDetail d);
    [LibraryImport(Lib, StringMarshalling = StringMarshalling.Utf8)] internal static partial int rm_cgt_hex_grundy(string code, ref uint o, nuint on, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_blue_red_string_value(in byte b, nuint n, out Dyadic o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_green_tree_value(in uint p, nuint n, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_green_graph_value(in uint e, nuint n, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_simplest_between(int hasLo, in Dyadic lo, int hasHi, in Dyadic hi, out Dyadic o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_sign_expansion(in Dyadic x, ref sbyte o, nuint on, out nuint len, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_from_sign_expansion(in sbyte s, nuint n, out Dyadic o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_canonical_options(in Dyadic x, out NOptions o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_thermograph_of_number(in Dyadic x, out NThermo o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_discrete_log(ulong b, ulong a, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_is_primitive(ulong a, out int o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_product_128(ulong al, ulong ah, ulong bl, ulong bh, out U128 o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_square_128(ulong al, ulong ah, out U128 o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_power_128(ulong al, ulong ah, ulong el, ulong eh, out U128 o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_nim_inverse_128(ulong al, ulong ah, out U128 o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_staircase_nim_winning_move(in ulong c, nuint n, out NMove o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_lasker_nim_grundy(ulong n, out ulong o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial int rm_cgt_lasker_nim_is_p_position(in ulong h, nuint n, out int o, ref NativeDetail d);
    [LibraryImport(Lib)] internal static partial nint rm_cgt_version();
}

/// <summary>Entry points for the tests of the loader.</summary>
internal static class LoaderProbe
{
    internal static string FileName => Native.ExpectedFileName;
    internal static bool Load(string path) => Native.TryLoad(path, typeof(Native).Assembly, null, out _);
    internal static string FailureMessage(string badPath)
    {
        var saved = Environment.GetEnvironmentVariable("RICEMATH_CGT_LIB");
        try
        {
            Environment.SetEnvironmentVariable("RICEMATH_CGT_LIB", badPath);
            // The library is already loaded in this process, so build the same text as the resolver.
            return Native.NotFoundMessage;
        }
        finally { Environment.SetEnvironmentVariable("RICEMATH_CGT_LIB", saved); }
    }
}
