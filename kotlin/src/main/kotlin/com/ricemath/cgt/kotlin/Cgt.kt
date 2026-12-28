package com.ricemath.cgt.kotlin

import com.ricemath.cgt.Cgt as JavaCgt
import com.ricemath.cgt.CgtException

/** A dyadic rational `num / 2^exp`. The fields are `num` and `exp`. */
typealias Dyadic = JavaCgt.Dyadic

/** An unsigned 128-bit value in two halves. The fields are `lo` and `hi`. */
typealias U128 = JavaCgt.U128

/** A result with a `found` flag and two numbers `a` and `b`. */
typealias Pair = JavaCgt.Pair

/** A heap game move. The fields are `found`, `heap` and `size`. */
typealias NimMove = JavaCgt.NimMove

/** A repeat of a sequence. The fields are `found`, `start` and `period`. */
typealias Period = JavaCgt.Period

/** The options of a surreal number. The fields are `hasLeft`, `hasRight`, `left` and `right`. */
typealias Options = JavaCgt.Options

/** A thermograph. The fields are `mast`, `temperature`, `left` and `right`. */
typealias Thermograph = JavaCgt.Thermograph

/** The error of a rejected call. Read `kind`, `field` and `reason`. */
typealias CgtError = CgtException

/**
 * The values of an octal game and the repeat that they show.
 * @property period the repeat, with `found` false when the list is too short to prove one
 * @property values the Grundy value of each heap size, starting at 0
 */
class OctalPeriodResult(val period: Period, val values: IntArray)

/** Gives the version of the loaded C library. */
fun version(): String = JavaCgt.version()

/** Decodes a C status [code] to its error kind. */
fun errorKind(code: Int): CgtException.Kind = JavaCgt.errorKind(code)

/** Gives the C category name for a status [code]. */
fun errorKindName(code: Int): String = JavaCgt.errorKindName(code)

/** Multiplies the nimbers [a] and [b]. */
fun nimProduct(a: Long, b: Long): Long = JavaCgt.nimProduct(a, b)

/** Squares the nimber [a]. */
fun nimSquare(a: Long): Long = JavaCgt.nimSquare(a)

/** Raises the nimber [a] to the power [e]. */
fun nimPower(a: Long, e: Long): Long = JavaCgt.nimPower(a, e)

/** Gives the nim inverse of [a]. Fails for 0. */
fun nimInverse(a: Long): Long = JavaCgt.nimInverse(a)

/** Gives the nim square root of [a]. */
fun nimSqrt(a: Long): Long = JavaCgt.nimSqrt(a)

/** Gives the field trace of the nimber [a]. */
fun nimTrace(a: Long): Long = JavaCgt.nimTrace(a)

/** Gives the multiplicative order of the nimber [a]. */
fun nimOrder(a: Long): Long = JavaCgt.nimOrder(a)

/** Gives the discrete logarithm of [a] to the base [base]. */
fun nimDiscreteLog(base: Long, a: Long): Long = JavaCgt.nimDiscreteLog(base, a)

/** Tells if [a] generates the multiplicative group of its field. */
fun nimIsPrimitive(a: Long): Boolean = JavaCgt.nimIsPrimitive(a)

/** Multiplies two 128-bit nimbers. */
fun nimProduct128(a: U128, b: U128): U128 = JavaCgt.nimProduct128(a, b)

/** Squares a 128-bit nimber. */
fun nimSquare128(a: U128): U128 = JavaCgt.nimSquare128(a)

/** Raises a 128-bit nimber [a] to the power [e]. */
fun nimPower128(a: U128, e: U128): U128 = JavaCgt.nimPower128(a, e)

/** Gives the nim inverse of a 128-bit nimber. */
fun nimInverse128(a: U128): U128 = JavaCgt.nimInverse128(a)

/** Gives the value of a Blue-Red Hackenbush string. Each byte of [blue] is 1 for blue and 0 for red. */
fun blueRedStringValue(blue: ByteArray): Dyadic = JavaCgt.blueRedStringValue(blue)

/** Gives the Grundy value of a green Hackenbush tree. [parent] holds the parent of each node. */
fun greenTreeValue(parent: IntArray): Long = JavaCgt.greenTreeValue(parent)

/** Gives the Grundy value of a green Hackenbush graph. [edges] holds pairs of end points. */
fun greenGraphValue(edges: IntArray): Long = JavaCgt.greenGraphValue(edges)

/** Finds a winning move in Nim for the heap sizes [heaps]. */
fun nimWinningMove(heaps: LongArray): NimMove = JavaCgt.nimWinningMove(heaps)

/** Tells if the heap sizes [heaps] are a P-position in misere Nim. */
fun misereNimIsPPosition(heaps: LongArray): Boolean = JavaCgt.misereNimIsPPosition(heaps)

/** Tells if the heap sizes [heaps] are a P-position in Moore's Nim with limit [k]. */
fun mooreNimIsPPosition(heaps: LongArray, k: Int = 1): Boolean = JavaCgt.mooreNimIsPPosition(heaps, k)

/** Finds a winning move in staircase Nim for the coin counts [coins]. */
fun staircaseNimWinningMove(coins: LongArray): NimMove = JavaCgt.staircaseNimWinningMove(coins)

/** Gives the Grundy value of Lasker's Nim for a heap of [n] tokens. */
fun laskerNimGrundy(n: Long): Long = JavaCgt.laskerNimGrundy(n)

/** Tells if the heap sizes [heaps] are a P-position in Lasker's Nim. */
fun laskerNimIsPPosition(heaps: LongArray): Boolean = JavaCgt.laskerNimIsPPosition(heaps)

/** Gives the Grundy values of a subtraction game with the move set [moves], for heap sizes 0 to [count] - 1. */
fun subtractionGrundy(moves: IntArray, count: Int = 64): IntArray {
    val out = IntArray(count)
    JavaCgt.subtractionGrundy(moves, out)
    return out
}

/** Finds the repeat of the subtraction game with the move set [moves]. */
fun subtractionPeriod(moves: IntArray): Period = JavaCgt.subtractionPeriod(moves)

/** Gives the Grundy values of the octal game [code] for heap sizes 0 to [count] - 1. */
fun octalGrundy(code: String, count: Int = 64): IntArray {
    val out = IntArray(count)
    JavaCgt.octalGrundy(code, out)
    return out
}

/** Gives the Grundy values of the octal game [code] and the repeat that [count] values prove. */
fun octalPeriod(code: String, count: Int = 256): OctalPeriodResult {
    val out = IntArray(count)
    val period = JavaCgt.octalPeriod(code, out)
    return OctalPeriodResult(period, out)
}

/** Gives the Grundy values of the hexadecimal game [code] for heap sizes 0 to [count] - 1. */
fun hexGrundy(code: String, count: Int = 64): IntArray {
    val out = IntArray(count)
    JavaCgt.hexGrundy(code, out)
    return out
}

/** Gives the birthday of the surreal number [x]. */
fun birthday(x: Dyadic): Long = JavaCgt.birthday(x)

/** Gives the simplest number between [lo] and [hi]. A null bound means no bound. */
fun simplestBetween(lo: Dyadic? = null, hi: Dyadic? = null): Dyadic = JavaCgt.simplestBetween(lo, hi)

/** Gives the sign expansion of [x]. [capacity] is the largest length that the call can return. */
fun signExpansion(x: Dyadic, capacity: Int = 256): ByteArray {
    val out = ByteArray(capacity)
    val length = JavaCgt.signExpansion(x, out)
    return out.copyOf(length)
}

/** Gives the number with the sign expansion [signs]. */
fun fromSignExpansion(signs: ByteArray): Dyadic = JavaCgt.fromSignExpansion(signs)

/** Gives the canonical options of the surreal number [x]. */
fun canonicalOptions(x: Dyadic): Options = JavaCgt.canonicalOptions(x)

/** Gives the thermograph of the surreal number [x]. */
fun thermographOfNumber(x: Dyadic): Thermograph = JavaCgt.thermographOfNumber(x)

/** Gives the Wythoff pair with the index [k]. */
fun wythoffPair(k: Long): Pair = JavaCgt.wythoffPair(k)

/** Tells if the position ([a], [b]) is a P-position in Wythoff's game. */
fun isWythoffPPosition(a: Long, b: Long): Boolean = JavaCgt.isWythoffPPosition(a, b)

/** Finds a winning move in Wythoff's game from the position ([a], [b]). */
fun wythoffWinningMove(a: Long, b: Long): Pair = JavaCgt.wythoffWinningMove(a, b)
