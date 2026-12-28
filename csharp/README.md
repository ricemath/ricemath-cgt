# ricemath-cgt for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md)

`ricemath-cgt` gives exact answers for two-player games with no luck.
It covers nimbers, heap games, surreal numbers, Hackenbush and Wythoff's game.
Call static methods of `RiceMath.Cgt.Cgt`. No third-party package is needed.
The assembly `RiceMath.Cgt` targets `net10.0` and calls the C library `ricemath_cgt_capi`.

## Install

Use the .NET 10 SDK or later. This command installs the package from a NuGet source that has it:

```text
dotnet add package RiceMath.Cgt
```

The package is built and tested here (`bash csharp/pack.sh`). It is not named as published on nuget.org
today: the upload is a separate step done by the repository `ricemath/ricemath-publish`.

The package has no package dependency. It has the C library in `runtimes/<rid>/native/` for these platforms:
`linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`. The loader finds that file with no setting.
The platform `win-arm64` is not built (the release workflows have no Windows Arm build), so the package has
no library for it; set `RICEMATH_CGT_LIB` there.

To build from the source instead, run these steps in a copy of this repository:

```text
cargo build --release -p ricemath-cgt-capi
dotnet build csharp/src/RiceMath.Cgt.csproj
dotnet add reference csharp/src/RiceMath.Cgt.csproj
```

Run `dotnet add reference` in the folder of your own project. Use the path of the project file in your copy.

Tell the assembly where the C library is. Set the environment variable `RICEMATH_CGT_LIB` to the full path of
`libricemath_cgt_capi.so` (Linux), `libricemath_cgt_capi.dylib` (macOS) or `ricemath_cgt_capi.dll` (Windows).
The assembly looks in this order: the file named by `RICEMATH_CGT_LIB`, the library in
`runtimes/<platform>/native/` next to the assembly, then the system search path.
When none works, the error names `RICEMATH_CGT_LIB` and the file name it expects.

## Example

```csharp
using RiceMath.Cgt;

Console.WriteLine(Cgt.NimProduct(2, 3));
var pair = Cgt.WythoffPair(3);
Console.WriteLine($"{pair.A} {pair.B}");
Console.WriteLine(Cgt.BlueRedStringValue([1, 1, 0]));
```

Output:

```text
1
4 7
Dyadic { Num = 3, Exp = 1 }
```

`Dyadic { Num = 3, Exp = 1 }` is 3 / 2^1, which is 3/2.

More examples, for the large nimbers, the nim games and the game codes:

```csharp
using RiceMath.Cgt;

Console.WriteLine(Cgt.NimSquare128(new U128(2, 0)));
Console.WriteLine(Cgt.NimInverse128(new U128(2, 0)));
Console.WriteLine(Cgt.NimDiscreteLog(2, 3));
Console.WriteLine(Cgt.NimIsPrimitive(0));
Console.WriteLine(Cgt.LaskerNimGrundy(3));
Console.WriteLine(Cgt.LaskerNimIsPPosition([5, 5]));
Console.WriteLine(Cgt.StaircaseNimWinningMove([2, 0, 1]));
Span<uint> hex = stackalloc uint[3];
Cgt.HexGrundy("4.0", hex);
Console.WriteLine($"{hex[0]} {hex[1]} {hex[2]}");
Console.WriteLine(Cgt.GreenGraphValue([0, 1, 1, 2, 2, 0]));
```

Output:

```text
U128 { Lo = 3, Hi = 0 }
U128 { Lo = 3, Hi = 0 }
2
False
4
True
NimMove { Found = True, Heap = 0, Size = 1 }
0 0 1
1
```

## Errors

Every method throws `CgtException` when the library rejects the input. The process goes on.
The exception has `Kind` (`InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`),
`ArgumentPosition` (the zero-based argument at fault), `Field`, `Reason`, and, when the library gives them,
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. No numeric status code is exposed.

```csharp
try { Cgt.NimInverse(0); }
catch (CgtException e)
{
    Console.WriteLine($"{e.Kind} argument={e.ArgumentPosition} field={e.Field} reason={e.Reason}");
}
```

Output:

```text
InvalidInput argument=0 field=a reason=the nimber 0 has no inverse
```

## Types

- A whole number is `ulong`. A slice is a `ReadOnlySpan<T>`; an output slice is a `Span<T>`.
- `Dyadic(long Num, uint Exp)` is Num / 2^Exp. `U128(ulong Lo, ulong Hi)` is a 128-bit number.
- Results of several values are `readonly record struct`: `Pair`, `NimMove`, `Period`, `Options` and `Thermograph`.
- The C library has no `float` forms and no callbacks, so there are no `float` overloads and no delegates.

## Functions not called from C#

These functions of the C header have no method, for the reason given:

- `rm_cgt_error_kind`: it turns a status code into a kind. The exception holds the kind, so no status code reaches you.
- `rm_cgt_error_kind_name`: it names a status code. `CgtException.Kind` is an enum; use `ToString()`.

## Functions

### Birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**C#:** `ulong Birthday(Dyadic x)`.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.


### BlueRedStringValue

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**C#:** `Dyadic BlueRedStringValue(ReadOnlySpan<byte> blue)`.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NoValue`).


### CanonicalOptions

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**C#:** `Options CanonicalOptions(Dyadic x)`.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.


### FromSignExpansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**C#:** `Dyadic FromSignExpansion(ReadOnlySpan<sbyte> signs)`.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational.


### GreenGraphValue

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**C#:** `ulong GreenGraphValue(ReadOnlySpan<uint> edges)`.

**Inputs:** `edges`: a flat list of vertex labels, two for each edge, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow.


### GreenTreeValue

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**C#:** `ulong GreenTreeValue(ReadOnlySpan<uint> parent)`.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit.


### HexGrundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**C#:** `void HexGrundy(string code, Span<uint> output)`.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `output`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `output` is filled.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).


### IsWythoffPPosition

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**C#:** `bool IsWythoffPPosition(ulong a, ulong b)`.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.


### LaskerNimGrundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**C#:** `ulong LaskerNimGrundy(ulong n)`.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.


### LaskerNimIsPPosition

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**C#:** `bool LaskerNimIsPPosition(ReadOnlySpan<ulong> heaps)`.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.


### MisereNimIsPPosition

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**C#:** `bool MisereNimIsPPosition(ReadOnlySpan<ulong> heaps)`.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.


### MooreNimIsPPosition

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**C#:** `bool MooreNimIsPPosition(ReadOnlySpan<ulong> heaps, uint k)`.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `InvalidInput` for `k`.


### NimDiscreteLog

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**C#:** `ulong NimDiscreteLog(ulong @base, ulong a)`.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`).


### NimInverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**C#:** `ulong NimInverse(ulong a)`.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.


### NimInverse128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**C#:** `U128 NimInverse128(U128 a)`.

**Inputs:** `a`: a nimber from 1 to 2^128 - 1, as `U128(Lo, Hi)`. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`, a `U128`.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.


### NimIsPrimitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**C#:** `bool NimIsPrimitive(ulong a)`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.


### NimOrder

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**C#:** `ulong NimOrder(ulong a)`.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.


### NimPower

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**C#:** `ulong NimPower(ulong a, ulong e)`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.


### NimPower128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**C#:** `U128 NimPower128(U128 a, U128 e)`.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Both are `U128(Lo, Hi)`. Neither has a unit.

**Result:** the nim power, a `U128`. An exponent of 0 gives 1.

**It fails when:** it never fails.


### NimProduct

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**C#:** `ulong NimProduct(ulong a, ulong b)`.

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.


### NimProduct128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**C#:** `U128 NimProduct128(U128 a, U128 b)`.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1, each as `U128(Lo, Hi)`. They have no unit.

**Result:** the nim product, a `U128`.

**It fails when:** it never fails.


### NimSqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**C#:** `ulong NimSqrt(ulong a)`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.


### NimSquare

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**C#:** `ulong NimSquare(ulong a)`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.


### NimSquare128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**C#:** `U128 NimSquare128(U128 a)`.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1, as `U128(Lo, Hi)`. It has no unit.

**Result:** the nim square, a `U128`.

**It fails when:** it never fails.


### NimTrace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**C#:** `ulong NimTrace(ulong a)`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.


### NimWinningMove

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**C#:** `NimMove NimWinningMove(ReadOnlySpan<ulong> heaps)`.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.


### OctalGrundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**C#:** `void OctalGrundy(string code, Span<uint> output)`.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192.


### OctalPeriod

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**C#:** `Period OctalPeriod(string code, Span<uint> output)`.

**Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).


### SignExpansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**C#:** `int SignExpansion(Dyadic x, Span<sbyte> output)`.

**Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `out` is too short (`InvalidInput` for `out`). Nothing is written then.


### SimplestBetween

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**C#:** `Dyadic SimplestBetween(Dyadic? lo, Dyadic? hi)`.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational.


### StaircaseNimWinningMove

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**C#:** `NimMove StaircaseNimWinningMove(ReadOnlySpan<ulong> coins)`.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** a `NimMove`: `Heap` is the index of the step and `Size` is the number of coins to move. `Found` is false when you are in a losing position.

**It fails when:** it never fails.


### SubtractionGrundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**C#:** `void SubtractionGrundy(ReadOnlySpan<uint> set, Span<uint> output)`.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit.


### SubtractionPeriod

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**C#:** `Period SubtractionPeriod(ReadOnlySpan<uint> set)`.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps.


### ThermographOfNumber

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**C#:** `Thermograph ThermographOfNumber(Dyadic x)`.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`).


### WythoffPair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**C#:** `Pair WythoffPair(ulong k)`.

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NoValue`).


### WythoffWinningMove

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**C#:** `Pair WythoffWinningMove(ulong a, ulong b)`.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.


Not in this language: thermograph. The record `Thermograph` is the result of `ThermographOfNumber`, and its members replace the constructor and the accessors.

## F#

```fsharp
open RiceMath.Cgt

printfn "%d" (Cgt.NimProduct(2UL, 3UL))
try Cgt.NimInverse 0UL |> ignore
with :? CgtException as e -> printfn "%A %s" e.Kind e.Field
```

Output:

```text
1
InvalidInput a
```

## Visual Basic

```vb
Imports RiceMath.Cgt

Module Program
    Sub Main()
        Console.WriteLine(Cgt.NimProduct(2UL, 3UL))
        Try
            Cgt.NimInverse(0UL)
        Catch e As CgtException
            Console.WriteLine("{0} {1}", e.Kind, e.Field)
        End Try
    End Sub
End Module
```

Output:

```text
1
InvalidInput a
```

## Release notes

### 0.1.2

- C# binding over the C library, with exact records, one exception class and four-thread safety.

More on GitHub: https://github.com/ricemath/ricemath-cgt/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
