package com.ricemath.cgt;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.Objects;

/**
 * Exact combinatorial game operations over the C library.
 * Unsigned integers use the bit patterns of Java long and int values.
 * Each method owns and closes a confined arena. No native call memory escapes.
 */
public final class Cgt {
    private Cgt() { }
    /** An exact value num / 2^exp.
     *
     * @param num num component
     *
     * @param exp exp component
     */
    public record Dyadic(long num, int exp) { }

    /** An unsigned 128-bit value, low half first.
     *
     * @param lo lo component
     *
     * @param hi hi component
     */
    public record U128(long lo, long hi) { }

    /** A pair of heap sizes; found says whether it exists.
     *
     * @param found found component
     *
     * @param a a component
     *
     * @param b b component
     */
    public record Pair(boolean found, long a, long b) { }

    /** A heap index and destination size (coins moved for staircase Nim).
     *
     * @param found found component
     *
     * @param heap heap component
     *
     * @param size size component
     */
    public record NimMove(boolean found, long heap, long size) { }

    /** The first repeating index and period length.
     *
     * @param found found component
     *
     * @param start start component
     *
     * @param period period component
     */
    public record Period(boolean found, long start, long period) { }

    /** Canonical options; presence flags identify valid bounds.
     *
     * @param hasLeft hasLeft component
     *
     * @param hasRight hasRight component
     *
     * @param left left component
     *
     * @param right right component
     */
    public record Options(boolean hasLeft, boolean hasRight, Dyadic left, Dyadic right) { }

    /** A wall point with exact coordinates.
     *
     * @param temperature temperature component
     *
     * @param value value component
     */
    public record Point(Dyadic temperature, Dyadic value) { }

    /** An exact mast, temperature and immutable walls.
     *
     * @param mast mast component
     *
     * @param temperature temperature component
     *
     * @param left left component
     *
     * @param right right component
     */
    public record Thermograph(Dyadic mast, Dyadic temperature, java.util.List<Point> left, java.util.List<Point> right) { }

    /** Read the native library version.
     * @return version text */
    public static String version() {
        return Native.string((MemorySegment) Native.invoke("version", ValueLayout.ADDRESS));
    }
    /** Decode a C status.
     * @param code C status
     * @return error category */
    public static CgtException.Kind errorKind(int code) {
        return CgtException.Kind.fromCode((Integer) Native.invoke("error_kind", Native.U32, code));
    }
    /** Name a C status.
     * @param code C status
     * @return native category name */
    public static String errorKindName(int code) {
        return Native.string((MemorySegment) Native.invoke("error_kind_name", ValueLayout.ADDRESS, code));
    }

    /** The nim product of two nimbers.
     *
     * @param a a input
     *
     * @param b b input
     *
     * @return The nim product of two nimbers.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long nimProduct(long a, long b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "nim_product", a, b, result);
            return result.get(Native.U64, 0);
        }
    }

    /** The nim square of a nimber.
     *
     * @param a a input
     *
     * @return The nim square of a nimber.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long nimSquare(long a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "nim_square", a, result);
            return result.get(Native.U64, 0);
        }
    }

    /** The nimber `a` to the power `e`.
     *
     * @param a a input
     *
     * @param e e input
     *
     * @return The nimber `a` to the power `e`.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long nimPower(long a, long e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "nim_power", a, e, result);
            return result.get(Native.U64, 0);
        }
    }

    /** The nim inverse of a nonzero nimber.
     *
     * @param a a input
     *
     * @return The nim inverse of a nonzero nimber.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long nimInverse(long a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "nim_inverse", a, result);
            return result.get(Native.U64, 0);
        }
    }

    /** The nim square root.
     *
     * @param a a input
     *
     * @return The nim square root.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long nimSqrt(long a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "nim_sqrt", a, result);
            return result.get(Native.U64, 0);
        }
    }

    /** The trace of a nimber over the field of 2.
     *
     * @param a a input
     *
     * @return The trace of a nimber over the field of 2.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long nimTrace(long a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "nim_trace", a, result);
            return result.get(Native.U64, 0);
        }
    }

    /** The multiplicative order of a nonzero nimber.
     *
     * @param a a input
     *
     * @return The multiplicative order of a nonzero nimber.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long nimOrder(long a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "nim_order", a, result);
            return result.get(Native.U64, 0);
        }
    }

    /** The discrete logarithm.
     *
     * @param base base input
     *
     * @param a a input
     *
     * @return The discrete logarithm.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long nimDiscreteLog(long base, long a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "nim_discrete_log", base, a, result);
            return result.get(Native.U64, 0);
        }
    }

    /** Whether the nimber generates the group.
     *
     * @param a a input
     *
     * @return Whether the nimber generates the group.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static boolean nimIsPrimitive(long a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(4, 8);
            Native.call(arena, "nim_is_primitive", a, result);
            return result.get(Native.U32, 0) != 0;
        }
    }

    /** The 128-bit nim product.
     *
     * @param a a input
     *
     * @param b b input
     *
     * @return The 128-bit nim product.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static U128 nimProduct128(U128 a, U128 b) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(a);
            Objects.requireNonNull(b);
            MemorySegment result = arena.allocate(16, 8);
            Native.call(arena, "nim_product_128", a.lo(), a.hi(), b.lo(), b.hi(), result);
            return new U128(result.get(Native.U64, 0), result.get(Native.U64, 8));
        }
    }

    /** The 128-bit nim square.
     *
     * @param a a input
     *
     * @return The 128-bit nim square.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static U128 nimSquare128(U128 a) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(a);
            MemorySegment result = arena.allocate(16, 8);
            Native.call(arena, "nim_square_128", a.lo(), a.hi(), result);
            return new U128(result.get(Native.U64, 0), result.get(Native.U64, 8));
        }
    }

    /** The 128-bit nim power.
     *
     * @param a a input
     *
     * @param e e input
     *
     * @return The 128-bit nim power.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static U128 nimPower128(U128 a, U128 e) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(a);
            Objects.requireNonNull(e);
            MemorySegment result = arena.allocate(16, 8);
            Native.call(arena, "nim_power_128", a.lo(), a.hi(), e.lo(), e.hi(), result);
            return new U128(result.get(Native.U64, 0), result.get(Native.U64, 8));
        }
    }

    /** The 128-bit nim inverse.
     *
     * @param a a input
     *
     * @return The 128-bit nim inverse.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static U128 nimInverse128(U128 a) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(a);
            MemorySegment result = arena.allocate(16, 8);
            Native.call(arena, "nim_inverse_128", a.lo(), a.hi(), result);
            return new U128(result.get(Native.U64, 0), result.get(Native.U64, 8));
        }
    }

    /** The value of a Blue-Red string.
     *
     * @param blue blue input
     *
     * @return The value of a Blue-Red string.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static Dyadic blueRedStringValue(byte[] blue) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(blue);
            MemorySegment blueMemory = Native.bytes(arena, blue);
            MemorySegment result = arena.allocate(16, 8);
            Native.call(arena, "blue_red_string_value", blueMemory, (long) blue.length, result);
            return Native.dyadic(result, 0);
        }
    }

    /** The nimber of a Green Hackenbush tree.
     *
     * @param parent parent input
     *
     * @return The nimber of a Green Hackenbush tree.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long greenTreeValue(int[] parent) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(parent);
            MemorySegment parentMemory = Native.ints(arena, parent);
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "green_tree_value", parentMemory, (long) parent.length, result);
            return result.get(Native.U64, 0);
        }
    }

    /** The nimber of a Green graph (flat pairs).
     *
     * @param edges edges input
     *
     * @return The nimber of a Green graph (flat pairs).
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long greenGraphValue(int[] edges) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(edges);
            MemorySegment edgesMemory = Native.ints(arena, edges);
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "green_graph_value", edgesMemory, (long) edges.length, result);
            return result.get(Native.U64, 0);
        }
    }

    /** Winning heap and size.
     *
     * @param heaps heaps input
     *
     * @return Winning heap and size.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static NimMove nimWinningMove(long[] heaps) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(heaps);
            MemorySegment heapsMemory = Native.longs(arena, heaps);
            MemorySegment result = arena.allocate(24, 8);
            Native.call(arena, "nim_winning_move", heapsMemory, (long) heaps.length, result);
            return new NimMove(result.get(Native.U32, 0) != 0, result.get(Native.U64, 8), result.get(Native.U64, 16));
        }
    }

    /** Misere P-position.
     *
     * @param heaps heaps input
     *
     * @return Misere P-position.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static boolean misereNimIsPPosition(long[] heaps) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(heaps);
            MemorySegment heapsMemory = Native.longs(arena, heaps);
            MemorySegment result = arena.allocate(4, 8);
            Native.call(arena, "misere_nim_is_p_position", heapsMemory, (long) heaps.length, result);
            return result.get(Native.U32, 0) != 0;
        }
    }

    /** Moore P-position.
     *
     * @param heaps heaps input
     *
     * @param k k input
     *
     * @return Moore P-position.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static boolean mooreNimIsPPosition(long[] heaps, int k) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(heaps);
            MemorySegment heapsMemory = Native.longs(arena, heaps);
            MemorySegment result = arena.allocate(4, 8);
            Native.call(arena, "moore_nim_is_p_position", heapsMemory, (long) heaps.length, k, result);
            return result.get(Native.U32, 0) != 0;
        }
    }

    /** Step and coins moved.
     *
     * @param coins coins input
     *
     * @return Step and coins moved.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static NimMove staircaseNimWinningMove(long[] coins) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(coins);
            MemorySegment coinsMemory = Native.longs(arena, coins);
            MemorySegment result = arena.allocate(24, 8);
            Native.call(arena, "staircase_nim_winning_move", coinsMemory, (long) coins.length, result);
            return new NimMove(result.get(Native.U32, 0) != 0, result.get(Native.U64, 8), result.get(Native.U64, 16));
        }
    }

    /** Saturating heap Grundy value.
     *
     * @param n n input
     *
     * @return Saturating heap Grundy value.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long laskerNimGrundy(long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "lasker_nim_grundy", n, result);
            return result.get(Native.U64, 0);
        }
    }

    /** Lasker P-position.
     *
     * @param heaps heaps input
     *
     * @return Lasker P-position.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static boolean laskerNimIsPPosition(long[] heaps) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(heaps);
            MemorySegment heapsMemory = Native.longs(arena, heaps);
            MemorySegment result = arena.allocate(4, 8);
            Native.call(arena, "lasker_nim_is_p_position", heapsMemory, (long) heaps.length, result);
            return result.get(Native.U32, 0) != 0;
        }
    }

    /** Fill the octal Grundy prefix.
     *
     * @param code code input
     *
     * @param out output buffer
     *
     * @throws CgtException if the C library rejects the call
     */
    public static void octalGrundy(String code, int[] out) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(code);
            MemorySegment codeMemory = Native.text(arena, code);
            Objects.requireNonNull(out);
            MemorySegment outMemory = Native.ints(arena, result);
            Native.call(arena, "octal_grundy", codeMemory, outMemory, (long) out.length);
            MemorySegment.copy(outMemory, Native.U32, 0, out, 0, out.length);
        }
    }

    /** Fill prefix; find period.
     *
     * @param code code input
     *
     * @param out output buffer
     *
     * @return Fill prefix; find period.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static Period octalPeriod(String code, int[] out) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(code);
            MemorySegment codeMemory = Native.text(arena, code);
            Objects.requireNonNull(out);
            MemorySegment outMemory = Native.ints(arena, result);
            MemorySegment result = arena.allocate(24, 8);
            Native.call(arena, "octal_period", codeMemory, outMemory, (long) out.length, result);
            MemorySegment.copy(outMemory, Native.U32, 0, out, 0, out.length);
            return new Period(result.get(Native.U32, 0) != 0, result.get(Native.U64, 8), result.get(Native.U64, 16));
        }
    }

    /** Fill hex Grundy prefix.
     *
     * @param code code input
     *
     * @param out output buffer
     *
     * @throws CgtException if the C library rejects the call
     */
    public static void hexGrundy(String code, int[] out) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(code);
            MemorySegment codeMemory = Native.text(arena, code);
            Objects.requireNonNull(out);
            MemorySegment outMemory = Native.ints(arena, result);
            Native.call(arena, "hex_grundy", codeMemory, outMemory, (long) out.length);
            MemorySegment.copy(outMemory, Native.U32, 0, out, 0, out.length);
        }
    }

    /** Fill Grundy prefix.
     *
     * @param set_ set_ input
     *
     * @param out output buffer
     *
     * @throws CgtException if the C library rejects the call
     */
    public static void subtractionGrundy(int[] set_, int[] out) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(set_);
            MemorySegment set_Memory = Native.ints(arena, set_);
            Objects.requireNonNull(out);
            MemorySegment outMemory = Native.ints(arena, result);
            Native.call(arena, "subtraction_grundy", set_Memory, (long) set_.length, outMemory, (long) out.length);
            MemorySegment.copy(outMemory, Native.U32, 0, out, 0, out.length);
        }
    }

    /** Preperiod and period.
     *
     * @param set_ set_ input
     *
     * @return Preperiod and period.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static Period subtractionPeriod(int[] set_) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(set_);
            MemorySegment set_Memory = Native.ints(arena, set_);
            MemorySegment result = arena.allocate(24, 8);
            Native.call(arena, "subtraction_period", set_Memory, (long) set_.length, result);
            return new Period(result.get(Native.U32, 0) != 0, result.get(Native.U64, 8), result.get(Native.U64, 16));
        }
    }

    /** Birthday of a finite surreal.
     *
     * @param x x input
     *
     * @return Birthday of a finite surreal.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static long birthday(Dyadic x) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(x);
            MemorySegment xMemory = Native.dyadic(arena, x);
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "birthday", xMemory, result);
            return result.get(Native.U64, 0);
        }
    }

    /** Simplest between bounds.
     *
     * @param lo nullable bound
     *
     * @param hi nullable bound
     *
     * @return Simplest between bounds.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static Dyadic simplestBetween(Dyadic lo, Dyadic hi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment loMemory = Native.dyadic(arena, lo);
            MemorySegment hiMemory = Native.dyadic(arena, hi);
            MemorySegment result = arena.allocate(16, 8);
            Native.call(arena, "simplest_between", lo == null ? 0 : 1, loMemory, hi == null ? 0 : 1, hiMemory, result);
            return Native.dyadic(result, 0);
        }
    }

    /** Fill signs; return length.
     *
     * @param x x input
     *
     * @param out output buffer
     *
     * @return Fill signs; return length.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static int signExpansion(Dyadic x, byte[] out) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(x);
            MemorySegment xMemory = Native.dyadic(arena, x);
            Objects.requireNonNull(out);
            MemorySegment outMemory = Native.bytes(arena, result);
            MemorySegment result = arena.allocate(8, 8);
            Native.call(arena, "sign_expansion", xMemory, outMemory, (long) out.length, result);
            MemorySegment.copy(outMemory, Native.BYTE, 0, out, 0, out.length);
            return Math.toIntExact(result.get(Native.U64, 0));
        }
    }

    /** Value of signs.
     *
     * @param signs signs input
     *
     * @return Value of signs.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static Dyadic fromSignExpansion(byte[] signs) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(signs);
            MemorySegment signsMemory = Native.bytes(arena, signs);
            MemorySegment result = arena.allocate(16, 8);
            Native.call(arena, "from_sign_expansion", signsMemory, (long) signs.length, result);
            return Native.dyadic(result, 0);
        }
    }

    /** Canonical options.
     *
     * @param x x input
     *
     * @return Canonical options.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static Options canonicalOptions(Dyadic x) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(x);
            MemorySegment xMemory = Native.dyadic(arena, x);
            MemorySegment result = arena.allocate(40, 8);
            Native.call(arena, "canonical_options", xMemory, result);
            return new Options(result.get(Native.U32, 0) != 0, result.get(Native.U32, 4) != 0, Native.dyadic(result, 8), Native.dyadic(result, 24));
        }
    }

    /** Mast, temperature, walls.
     *
     * @param x x input
     *
     * @return Mast, temperature, walls.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static Thermograph thermographOfNumber(Dyadic x) {
        try (Arena arena = Arena.ofConfined()) {
            Objects.requireNonNull(x);
            MemorySegment xMemory = Native.dyadic(arena, x);
            MemorySegment result = arena.allocate(2096, 8);
            Native.call(arena, "thermograph_of_number", xMemory, result);
            return new Thermograph(Native.dyadic(result, 0), Native.dyadic(result, 16), wall(result, 48, result.get(Native.U64, 32)), wall(result, 1072, result.get(Native.U64, 40)));
        }
    }

    /** Wythoff P-position at index k.
     *
     * @param k k input
     *
     * @return Wythoff P-position at index k.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static Pair wythoffPair(long k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(24, 8);
            Native.call(arena, "wythoff_pair", k, result);
            return new Pair(result.get(Native.U32, 0) != 0, result.get(Native.U64, 8), result.get(Native.U64, 16));
        }
    }

    /** Wythoff P-position.
     *
     * @param a a input
     *
     * @param b b input
     *
     * @return Wythoff P-position.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static boolean isWythoffPPosition(long a, long b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(4, 8);
            Native.call(arena, "is_wythoff_p_position", a, b, result);
            return result.get(Native.U32, 0) != 0;
        }
    }

    /** Winning destination.
     *
     * @param a a input
     *
     * @param b b input
     *
     * @return Winning destination.
     *
     * @throws CgtException if the C library rejects the call
     */
    public static Pair wythoffWinningMove(long a, long b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment result = arena.allocate(24, 8);
            Native.call(arena, "wythoff_winning_move", a, b, result);
            return new Pair(result.get(Native.U32, 0) != 0, result.get(Native.U64, 8), result.get(Native.U64, 16));
        }
    }

    private static java.util.List<Point> wall(MemorySegment memory, long offset, long length) {
        var points = new java.util.ArrayList<Point>();
        for (long i = 0; i < length; i++) {
            points.add(new Point(Native.dyadic(memory, offset + i * 32),
                Native.dyadic(memory, offset + i * 32 + 16)));
        }
        return java.util.List.copyOf(points);
    }
}
