using System.Runtime.InteropServices;

namespace RiceMath.Cgt;

/// <summary>The dyadic rational Num / 2^Exp.</summary>
/// <param name="Num">The numerator.</param>
/// <param name="Exp">The power of two in the denominator.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Dyadic(long Num, uint Exp);

/// <summary>A 128-bit unsigned value as two 64-bit halves.</summary>
/// <param name="Lo">The low half.</param>
/// <param name="Hi">The high half.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct U128(ulong Lo, ulong Hi);

/// <summary>A pair of Wythoff numbers, or a move to such a pair.</summary>
/// <param name="Found">True when a pair exists.</param>
/// <param name="A">The first number.</param>
/// <param name="B">The second number.</param>
public readonly record struct Pair(bool Found, ulong A, ulong B);

/// <summary>A move in a heap game.</summary>
/// <param name="Found">True when a winning move exists.</param>
/// <param name="Heap">The zero-based heap index.</param>
/// <param name="Size">The new size of the heap, or the number of coins moved.</param>
public readonly record struct NimMove(bool Found, ulong Heap, ulong Size);

/// <summary>The preperiod and period of a sequence.</summary>
/// <param name="Found">True when a period was found.</param>
/// <param name="Start">The length of the preperiod.</param>
/// <param name="Length">The length of the period.</param>
public readonly record struct Period(bool Found, ulong Start, ulong Length);

/// <summary>The canonical Left and Right options of a number.</summary>
/// <param name="HasLeft">True when a Left option exists.</param>
/// <param name="HasRight">True when a Right option exists.</param>
/// <param name="Left">The Left option.</param>
/// <param name="Right">The Right option.</param>
public readonly record struct Options(bool HasLeft, bool HasRight, Dyadic Left, Dyadic Right);

/// <summary>A point of a wall of a thermograph.</summary>
/// <param name="Temperature">The temperature.</param>
/// <param name="Value">The value.</param>
public readonly record struct WallPoint(Dyadic Temperature, Dyadic Value);

/// <summary>The thermograph of a number.</summary>
/// <param name="Mast">The mast value.</param>
/// <param name="Temperature">The temperature.</param>
/// <param name="Left">The points of the left wall.</param>
/// <param name="Right">The points of the right wall.</param>
public readonly record struct Thermograph(Dyadic Mast, Dyadic Temperature, WallPoint[] Left, WallPoint[] Right);
