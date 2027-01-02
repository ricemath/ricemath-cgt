# ricemath-cgt for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-cgt/blob/main/blood/README.md)

`ricemath-cgt` gives exact answers for two-player games with no luck.
It covers nimbers, heap games, surreal numbers, Hackenbush and Wythoff's game.
This page is for VB.NET on .NET 10 or newer. Visual Basic calls the assembly `RiceMath.Cgt` of the page [C# and .NET](../csharp/README.md). There is no second wrapper.
VBA in Office is not covered. For Excel, use the page [Excel](../docs/excel.md).

## Install

Use the .NET 10 SDK or later.

```sh
dotnet add package RiceMath.Cgt --version 0.1.2
```

If the registry does not have this version, build it from the source. Build the C library and add a project reference.
Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-cgt-capi
```

Add this line to your `.vbproj` file. Use the path of `csharp/src/RiceMath.Cgt.csproj` in your copy:

```xml
<ProjectReference Include="../csharp/src/RiceMath.Cgt.csproj" />
```

Tell the assembly where the C library is. Set the environment variable `RICEMATH_CGT_LIB` to the full path of
the built library: `target/release/libricemath_cgt_capi.so` (Linux), `libricemath_cgt_capi.dylib` (macOS) or
`ricemath_cgt_capi.dll` (Windows).

## Example

Save this complete program as `Program.vb`:

```vb
Imports RiceMath.Cgt

Module Program
    Sub Main()
        Console.WriteLine(Cgt.NimProduct(2UL, 3UL))
        Dim pair As Pair = Cgt.WythoffPair(3UL)
        Console.WriteLine("{0} {1}", pair.A, pair.B)
        Dim value As Dyadic = Cgt.BlueRedStringValue(New Byte() {1, 1, 0})
        Console.WriteLine("{0}/2^{1}", value.Num, value.Exp)
        Try
            Cgt.NimInverse(0UL)
        Catch e As CgtException
            Console.WriteLine("{0} {1}: {2}", e.Kind, e.Field, e.Reason)
        End Try
    End Sub
End Module
```

Build and run it with the project file `vb/example/Example.vbproj`:

```sh
RICEMATH_CGT_LIB="$PWD/target/release/libricemath_cgt_capi.so" dotnet run --project vb/example/Example.vbproj
```

The output is:

```text
1
4 7
3/2^1
InvalidInput a: the nimber 0 has no inverse
```

The first line is the nim product of 2 and 3. The second line is the first pair of Wythoff's game for k = 3.
The third line is the value of a blue-red stalk with the edges blue, blue, red. It is 3/2.

## Errors

A call throws `CgtException` when the library rejects the input. The program goes on.
Read `Kind` (`InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`), `Field` (the name of the input that
was rejected), `Reason` and `ArgumentPosition` (the zero-based argument, or nothing). Use `Catch e As CgtException`
as in the example.

## Numbers and results

A whole number is `ULong`. A list is an array; the call takes it as `ReadOnlySpan(Of T)`. An output list is an array that you
make with the size you need. `Dyadic(Num, Exp)` is Num / 2^Exp. `U128(Lo, Hi)` is a 128-bit number.
A result of several values is a structure: `Pair`, `NimMove`, `Period`, `Options` or `Thermograph`.
The library has no `Single` form and no result with a standard deviation or a note: every result is exact.
There is no callback in this release.

## Functions

Each call is a shared method of `RiceMath.Cgt.Cgt`. This table has one line for each function. The sections after it give the inputs, the result and the failures.

| Function | Visual Basic call |
| --- | --- |
| Birthday | `Cgt.Birthday(x As Dyadic) As ULong` |
| BlueRedStringValue | `Cgt.BlueRedStringValue(blue As ReadOnlySpan(Of Byte)) As Dyadic` |
| CanonicalOptions | `Cgt.CanonicalOptions(x As Dyadic) As Options` |
| FromSignExpansion | `Cgt.FromSignExpansion(signs As ReadOnlySpan(Of SByte)) As Dyadic` |
| GreenGraphValue | `Cgt.GreenGraphValue(edges As ReadOnlySpan(Of UInteger)) As ULong` |
| GreenTreeValue | `Cgt.GreenTreeValue(parent As ReadOnlySpan(Of UInteger)) As ULong` |
| HexGrundy | `Cgt.HexGrundy(code As String, output As Span(Of UInteger))` |
| IsWythoffPPosition | `Cgt.IsWythoffPPosition(a As ULong, b As ULong) As Boolean` |
| LaskerNimGrundy | `Cgt.LaskerNimGrundy(n As ULong) As ULong` |
| LaskerNimIsPPosition | `Cgt.LaskerNimIsPPosition(heaps As ReadOnlySpan(Of ULong)) As Boolean` |
| MisereNimIsPPosition | `Cgt.MisereNimIsPPosition(heaps As ReadOnlySpan(Of ULong)) As Boolean` |
| MooreNimIsPPosition | `Cgt.MooreNimIsPPosition(heaps As ReadOnlySpan(Of ULong), k As UInteger) As Boolean` |
| NimDiscreteLog | `Cgt.NimDiscreteLog([Base] As ULong, a As ULong) As ULong` |
| NimInverse | `Cgt.NimInverse(a As ULong) As ULong` |
| NimInverse128 | `Cgt.NimInverse128(a As U128) As U128` |
| NimIsPrimitive | `Cgt.NimIsPrimitive(a As ULong) As Boolean` |
| NimOrder | `Cgt.NimOrder(a As ULong) As ULong` |
| NimPower | `Cgt.NimPower(a As ULong, e As ULong) As ULong` |
| NimPower128 | `Cgt.NimPower128(a As U128, e As U128) As U128` |
| NimProduct | `Cgt.NimProduct(a As ULong, b As ULong) As ULong` |
| NimProduct128 | `Cgt.NimProduct128(a As U128, b As U128) As U128` |
| NimSqrt | `Cgt.NimSqrt(a As ULong) As ULong` |
| NimSquare | `Cgt.NimSquare(a As ULong) As ULong` |
| NimSquare128 | `Cgt.NimSquare128(a As U128) As U128` |
| NimTrace | `Cgt.NimTrace(a As ULong) As ULong` |
| NimWinningMove | `Cgt.NimWinningMove(heaps As ReadOnlySpan(Of ULong)) As NimMove` |
| OctalGrundy | `Cgt.OctalGrundy(code As String, output As Span(Of UInteger))` |
| OctalPeriod | `Cgt.OctalPeriod(code As String, output As Span(Of UInteger)) As Period` |
| SignExpansion | `Cgt.SignExpansion(x As Dyadic, output As Span(Of SByte)) As Integer` |
| SimplestBetween | `Cgt.SimplestBetween(lo As Dyadic?, hi As Dyadic?) As Dyadic` |
| StaircaseNimWinningMove | `Cgt.StaircaseNimWinningMove(coins As ReadOnlySpan(Of ULong)) As NimMove` |
| SubtractionGrundy | `Cgt.SubtractionGrundy(set As ReadOnlySpan(Of UInteger), output As Span(Of UInteger))` |
| SubtractionPeriod | `Cgt.SubtractionPeriod(set As ReadOnlySpan(Of UInteger)) As Period` |
| ThermographOfNumber | `Cgt.ThermographOfNumber(x As Dyadic) As Thermograph` |
| WythoffPair | `Cgt.WythoffPair(k As ULong) As Pair` |
| WythoffWinningMove | `Cgt.WythoffWinningMove(a As ULong, b As ULong) As Pair` |

### Birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**Visual Basic:** `Function Birthday(x As Dyadic) As ULong`.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.


### BlueRedStringValue

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**Visual Basic:** `Function BlueRedStringValue(blue As ReadOnlySpan(Of Byte)) As Dyadic`.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NoValue`).


### CanonicalOptions

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**Visual Basic:** `Function CanonicalOptions(x As Dyadic) As Options`.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.


### FromSignExpansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**Visual Basic:** `Function FromSignExpansion(signs As ReadOnlySpan(Of SByte)) As Dyadic`.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational.


### GreenGraphValue

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**Visual Basic:** `Function GreenGraphValue(edges As ReadOnlySpan(Of UInteger)) As ULong`.

**Inputs:** `edges`: a flat list of vertex labels, two for each edge, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow.


### GreenTreeValue

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**Visual Basic:** `Function GreenTreeValue(parent As ReadOnlySpan(Of UInteger)) As ULong`.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit.


### HexGrundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**Visual Basic:** `Sub HexGrundy(code As String, output As Span(Of UInteger))`.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `output`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `output` is filled.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).


### IsWythoffPPosition

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**Visual Basic:** `Function IsWythoffPPosition(a As ULong, b As ULong) As Boolean`.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.


### LaskerNimGrundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**Visual Basic:** `Function LaskerNimGrundy(n As ULong) As ULong`.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.


### LaskerNimIsPPosition

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**Visual Basic:** `Function LaskerNimIsPPosition(heaps As ReadOnlySpan(Of ULong)) As Boolean`.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.


### MisereNimIsPPosition

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**Visual Basic:** `Function MisereNimIsPPosition(heaps As ReadOnlySpan(Of ULong)) As Boolean`.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.


### MooreNimIsPPosition

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**Visual Basic:** `Function MooreNimIsPPosition(heaps As ReadOnlySpan(Of ULong), k As UInteger) As Boolean`.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `InvalidInput` for `k`.


### NimDiscreteLog

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**Visual Basic:** `Function NimDiscreteLog([Base] As ULong, a As ULong) As ULong`.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`).


### NimInverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**Visual Basic:** `Function NimInverse(a As ULong) As ULong`.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.


### NimInverse128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**Visual Basic:** `Function NimInverse128(a As U128) As U128`.

**Inputs:** `a`: a nimber from 1 to 2^128 - 1, as `U128(Lo, Hi)`. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`, a `U128`.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.


### NimIsPrimitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**Visual Basic:** `Function NimIsPrimitive(a As ULong) As Boolean`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.


### NimOrder

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**Visual Basic:** `Function NimOrder(a As ULong) As ULong`.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.


### NimPower

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**Visual Basic:** `Function NimPower(a As ULong, e As ULong) As ULong`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.


### NimPower128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**Visual Basic:** `Function NimPower128(a As U128, e As U128) As U128`.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Both are `U128(Lo, Hi)`. Neither has a unit.

**Result:** the nim power, a `U128`. An exponent of 0 gives 1.

**It fails when:** it never fails.


### NimProduct

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**Visual Basic:** `Function NimProduct(a As ULong, b As ULong) As ULong`.

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.


### NimProduct128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**Visual Basic:** `Function NimProduct128(a As U128, b As U128) As U128`.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1, each as `U128(Lo, Hi)`. They have no unit.

**Result:** the nim product, a `U128`.

**It fails when:** it never fails.


### NimSqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**Visual Basic:** `Function NimSqrt(a As ULong) As ULong`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.


### NimSquare

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**Visual Basic:** `Function NimSquare(a As ULong) As ULong`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.


### NimSquare128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**Visual Basic:** `Function NimSquare128(a As U128) As U128`.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1, as `U128(Lo, Hi)`. It has no unit.

**Result:** the nim square, a `U128`.

**It fails when:** it never fails.


### NimTrace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**Visual Basic:** `Function NimTrace(a As ULong) As ULong`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.


### NimWinningMove

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**Visual Basic:** `Function NimWinningMove(heaps As ReadOnlySpan(Of ULong)) As NimMove`.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.


### OctalGrundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**Visual Basic:** `Sub OctalGrundy(code As String, output As Span(Of UInteger))`.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192.


### OctalPeriod

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**Visual Basic:** `Function OctalPeriod(code As String, output As Span(Of UInteger)) As Period`.

**Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).


### SignExpansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**Visual Basic:** `Function SignExpansion(x As Dyadic, output As Span(Of SByte)) As Integer`.

**Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `out` is too short (`InvalidInput` for `out`). Nothing is written then.


### SimplestBetween

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**Visual Basic:** `Function SimplestBetween(lo As Dyadic?, hi As Dyadic?) As Dyadic`.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational.


### StaircaseNimWinningMove

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**Visual Basic:** `Function StaircaseNimWinningMove(coins As ReadOnlySpan(Of ULong)) As NimMove`.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** a `NimMove`: `Heap` is the index of the step and `Size` is the number of coins to move. `Found` is false when you are in a losing position.

**It fails when:** it never fails.


### SubtractionGrundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**Visual Basic:** `Sub SubtractionGrundy(set As ReadOnlySpan(Of UInteger), output As Span(Of UInteger))`.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit.


### SubtractionPeriod

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**Visual Basic:** `Function SubtractionPeriod(set As ReadOnlySpan(Of UInteger)) As Period`.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps.


### ThermographOfNumber

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**Visual Basic:** `Function ThermographOfNumber(x As Dyadic) As Thermograph`.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`).


### WythoffPair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**Visual Basic:** `Function WythoffPair(k As ULong) As Pair`.

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NoValue`).


### WythoffWinningMove

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**Visual Basic:** `Function WythoffWinningMove(a As ULong, b As ULong) As Pair`.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.

Not in this language: thermograph. The structure `Thermograph` is the result of `ThermographOfNumber`, and its members replace the constructor and the accessors.

## Release notes

The package version is 0.1.2.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
