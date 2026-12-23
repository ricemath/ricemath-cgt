using System.Runtime.InteropServices;

namespace RiceMath.Cgt;

/// <summary>Exact functions for games with no luck. Each method calls the C library.</summary>
public static class Cgt
{
    private static class Z<T> { public static readonly T[] One = new T[1]; }

    private static ref readonly T In<T>(ReadOnlySpan<T> s) =>
        ref (s.IsEmpty ? ref Z<T>.One[0] : ref MemoryMarshal.GetReference(s));

    private static ref T Out<T>(Span<T> s) =>
        ref (s.IsEmpty ? ref Z<T>.One[0] : ref MemoryMarshal.GetReference(s));

    /// <summary>The version of the loaded C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_cgt_version()) ?? string.Empty;

    private delegate int U64Call(out ulong o, ref NativeDetail d);

    private static ulong U(U64Call call)
    {
        var d = default(NativeDetail);
        CgtException.Check(call(out var r, ref d), in d);
        return r;
    }

    /// <summary>Nim product of two nimbers.</summary>
    public static ulong NimProduct(ulong a, ulong b) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_nim_product(a, b, out o, ref d));
    /// <summary>Nim square of a nimber.</summary>
    public static ulong NimSquare(ulong a) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_nim_square(a, out o, ref d));
    /// <summary>Nim power a^e.</summary>
    public static ulong NimPower(ulong a, ulong e) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_nim_power(a, e, out o, ref d));
    /// <summary>Nim inverse of a non-zero nimber.</summary>
    public static ulong NimInverse(ulong a) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_nim_inverse(a, out o, ref d));
    /// <summary>Nim square root.</summary>
    public static ulong NimSqrt(ulong a) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_nim_sqrt(a, out o, ref d));
    /// <summary>Trace of a nimber over the field of two nimbers.</summary>
    public static ulong NimTrace(ulong a) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_nim_trace(a, out o, ref d));
    /// <summary>Multiplicative order of a non-zero nimber.</summary>
    public static ulong NimOrder(ulong a) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_nim_order(a, out o, ref d));
    /// <summary>Discrete logarithm of a to the given base.</summary>
    public static ulong NimDiscreteLog(ulong @base, ulong a) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_nim_discrete_log(@base, a, out o, ref d));
    /// <summary>The Grundy value of Lasker's Nim with n tokens.</summary>
    public static ulong LaskerNimGrundy(ulong n) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_lasker_nim_grundy(n, out o, ref d));
    /// <summary>The birthday of a number.</summary>
    public static ulong Birthday(Dyadic x) => U((out ulong o, ref NativeDetail d) => Native.rm_cgt_birthday(in x, out o, ref d));

    private delegate int BoolCall(out int o, ref NativeDetail d);

    private static bool B(BoolCall call)
    {
        var d = default(NativeDetail);
        CgtException.Check(call(out var r, ref d), in d);
        return r != 0;
    }

    /// <summary>True when the nimber generates the multiplicative group.</summary>
    public static bool NimIsPrimitive(ulong a) => B((out int o, ref NativeDetail d) => Native.rm_cgt_nim_is_primitive(a, out o, ref d));
    /// <summary>True when (a, b) is a P-position of Wythoff's game.</summary>
    public static bool IsWythoffPPosition(ulong a, ulong b) => B((out int o, ref NativeDetail d) => Native.rm_cgt_is_wythoff_p_position(a, b, out o, ref d));
    /// <summary>True when the heaps are a P-position of misere Nim.</summary>
    public static bool MisereNimIsPPosition(ReadOnlySpan<ulong> heaps)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_misere_nim_is_p_position(in In(heaps), (nuint)heaps.Length, out var r, ref d), in d);
        return r != 0;
    }
    /// <summary>True when the heaps are a P-position of Moore's Nim with the given k.</summary>
    public static bool MooreNimIsPPosition(ReadOnlySpan<ulong> heaps, uint k)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_moore_nim_is_p_position(in In(heaps), (nuint)heaps.Length, k, out var r, ref d), in d);
        return r != 0;
    }
    /// <summary>True when the heaps are a P-position of Lasker's Nim.</summary>
    public static bool LaskerNimIsPPosition(ReadOnlySpan<ulong> heaps)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_lasker_nim_is_p_position(in In(heaps), (nuint)heaps.Length, out var r, ref d), in d);
        return r != 0;
    }

    /// <summary>Nim product of two 128-bit nimbers.</summary>
    public static U128 NimProduct128(U128 a, U128 b)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_nim_product_128(a.Lo, a.Hi, b.Lo, b.Hi, out var r, ref d), in d);
        return r;
    }
    /// <summary>Nim square of a 128-bit nimber.</summary>
    public static U128 NimSquare128(U128 a)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_nim_square_128(a.Lo, a.Hi, out var r, ref d), in d);
        return r;
    }
    /// <summary>Nim power of a 128-bit nimber.</summary>
    public static U128 NimPower128(U128 a, U128 e)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_nim_power_128(a.Lo, a.Hi, e.Lo, e.Hi, out var r, ref d), in d);
        return r;
    }
    /// <summary>Nim inverse of a 128-bit nimber.</summary>
    public static U128 NimInverse128(U128 a)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_nim_inverse_128(a.Lo, a.Hi, out var r, ref d), in d);
        return r;
    }

    /// <summary>The k-th pair of Wythoff numbers.</summary>
    public static Pair WythoffPair(ulong k)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_wythoff_pair(k, out var r, ref d), in d);
        return new Pair(r.found != 0, r.a, r.b);
    }
    /// <summary>A winning move of Wythoff's game, when one exists.</summary>
    public static Pair WythoffWinningMove(ulong a, ulong b)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_wythoff_winning_move(a, b, out var r, ref d), in d);
        return new Pair(r.found != 0, r.a, r.b);
    }

    /// <summary>A winning move of Nim.</summary>
    public static NimMove NimWinningMove(ReadOnlySpan<ulong> heaps)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_nim_winning_move(in In(heaps), (nuint)heaps.Length, out var r, ref d), in d);
        return new NimMove(r.found != 0, r.heap, r.size);
    }
    /// <summary>A winning move of staircase Nim; Size is the number of coins moved.</summary>
    public static NimMove StaircaseNimWinningMove(ReadOnlySpan<ulong> coins)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_staircase_nim_winning_move(in In(coins), (nuint)coins.Length, out var r, ref d), in d);
        return new NimMove(r.found != 0, r.heap, r.size);
    }

    /// <summary>Fill <paramref name="output"/> with Grundy values of a subtraction game.</summary>
    public static void SubtractionGrundy(ReadOnlySpan<uint> set, Span<uint> output)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_subtraction_grundy(in In(set), (nuint)set.Length, ref Out(output), (nuint)output.Length, ref d), in d);
    }
    /// <summary>The period of the Grundy sequence of a subtraction game.</summary>
    public static Period SubtractionPeriod(ReadOnlySpan<uint> set)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_subtraction_period(in In(set), (nuint)set.Length, out var r, ref d), in d);
        return new Period(r.found != 0, r.start, r.period);
    }
    /// <summary>Fill <paramref name="output"/> with Grundy values of an octal game.</summary>
    public static void OctalGrundy(string code, Span<uint> output)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_octal_grundy(code, ref Out(output), (nuint)output.Length, ref d), in d);
    }
    /// <summary>Fill <paramref name="output"/> with Grundy values of an octal game and find its period.</summary>
    public static Period OctalPeriod(string code, Span<uint> output)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_octal_period(code, ref Out(output), (nuint)output.Length, out var r, ref d), in d);
        return new Period(r.found != 0, r.start, r.period);
    }
    /// <summary>Fill <paramref name="output"/> with Grundy values of a hexadecimal game.</summary>
    public static void HexGrundy(string code, Span<uint> output)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_hex_grundy(code, ref Out(output), (nuint)output.Length, ref d), in d);
    }

    /// <summary>The value of a Blue-Red Hackenbush string; 1 is blue and 0 is red.</summary>
    public static Dyadic BlueRedStringValue(ReadOnlySpan<byte> blue)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_blue_red_string_value(in In(blue), (nuint)blue.Length, out var r, ref d), in d);
        return r;
    }
    /// <summary>The nimber of a Green Hackenbush tree, from the parent of each node.</summary>
    public static ulong GreenTreeValue(ReadOnlySpan<uint> parent)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_green_tree_value(in In(parent), (nuint)parent.Length, out var r, ref d), in d);
        return r;
    }
    /// <summary>The nimber of a Green Hackenbush graph; edges are flat pairs of endpoints.</summary>
    public static ulong GreenGraphValue(ReadOnlySpan<uint> edges)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_green_graph_value(in In(edges), (nuint)edges.Length, out var r, ref d), in d);
        return r;
    }

    /// <summary>The simplest number between two bounds; a null bound is absent.</summary>
    public static Dyadic SimplestBetween(Dyadic? lo, Dyadic? hi)
    {
        var d = default(NativeDetail);
        var l = lo.GetValueOrDefault();
        var h = hi.GetValueOrDefault();
        CgtException.Check(Native.rm_cgt_simplest_between(lo.HasValue ? 1 : 0, in l, hi.HasValue ? 1 : 0, in h, out var r, ref d), in d);
        return r;
    }
    /// <summary>Write the sign expansion of a number to <paramref name="output"/> and return its length.</summary>
    public static int SignExpansion(Dyadic x, Span<sbyte> output)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_sign_expansion(in x, ref Out(output), (nuint)output.Length, out var len, ref d), in d);
        return checked((int)len);
    }
    /// <summary>The number of a sign expansion; +1 and -1 are the signs.</summary>
    public static Dyadic FromSignExpansion(ReadOnlySpan<sbyte> signs)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_from_sign_expansion(in In(signs), (nuint)signs.Length, out var r, ref d), in d);
        return r;
    }
    /// <summary>The canonical options of a number.</summary>
    public static Options CanonicalOptions(Dyadic x)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_canonical_options(in x, out var r, ref d), in d);
        return new Options(r.has_left != 0, r.has_right != 0, r.left, r.right);
    }
    /// <summary>The thermograph of a number.</summary>
    public static Thermograph ThermographOfNumber(Dyadic x)
    {
        var d = default(NativeDetail);
        CgtException.Check(Native.rm_cgt_thermograph_of_number(in x, out var r, ref d), in d);
        return new Thermograph(r.mast, r.temperature, Points(r.left, r.left_len), Points(r.right, r.right_len));
    }

    private static WallPoint[] Points(Wall wall, nuint len)
    {
        ReadOnlySpan<Dyadic> s = wall;
        var n = checked((int)len);
        if (n > 32) throw new InvalidOperationException("wall too long");
        var points = new WallPoint[n];
        for (var i = 0; i < points.Length; i++) points[i] = new WallPoint(s[2 * i], s[2 * i + 1]);
        return points;
    }
}
