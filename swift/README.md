# ricemath-cgt for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cgt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cgt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cgt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cgt/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-cgt/blob/main/blood/README.md)

`ricemath-cgt` gives exact answers for two-player games with no luck.
It covers nimbers, heap games, surreal numbers, Hackenbush and Wythoff's game.
The Swift package is a thin layer over the C library of this project. It gives you functions that
throw, result types with field names and an enum for the error kind. The C library does the calculation.

## Install

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
The package is not on a package index. Build the C library with cargo, then use the `swift/` folder
as a path dependency. Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-cgt-capi
```

In the `Package.swift` of your program, add the folder of the package and the product:

```swift-package
dependencies: [.package(path: "/absolute/path/to/ricemath-cgt/swift")],
targets: [.executableTarget(name: "App", dependencies: [.product(name: "RiceMathCgt", package: "swift")])]
```

Then tell the linker where the C library is, and build:

```sh
swift build -Xlinker -L -Xlinker /absolute/path/to/ricemath-cgt/target/release \
  -Xlinker -rpath -Xlinker /absolute/path/to/ricemath-cgt/target/release
```

The library file is `libricemath_cgt_capi.so`. The manifest of the package has no unsafe flags.

## Example

Save this complete program as `main.swift` in the folder `Sources/App` of your program:

```swift
import RiceMathCgt

let move = try nimWinningMove([3, 4, 5])
print("heap \(move.heap): \(move.size)")
print(try octalGrundy("0.77", count: 6).map(String.init).joined(separator: " "))
print(try signExpansion(Dyadic(num: 3, exp: 1)).map(String.init).joined(separator: " "))
do {
    _ = try nimInverse(0)
} catch let error as CgtError {
    print("\(error.kind.name) \(error.field): \(error.reason)")
}
```

Build and run it with the commands above and `swift run App`. The output is:

```text
heap 0: 1
0 1 2 3 1 4
1 1 -1
INVALID_INPUT a: the nimber 0 has no inverse
```

Reduce heap 0 to one token. `found` is false when no winning move exists.
The second line is the Grundy values of the octal game `0.77` for heap sizes 0 to 5.
The third line is the sign expansion of 3/2: plus, plus, minus.

## Numbers and errors

`UInt64` stores each nimber. `UInt32` stores each 32-bit input. `U128(lo:hi:)` stores two unsigned halves.
`Dyadic(num:exp:)` holds the exact fraction `num / 2^exp`. Use `Dyadic(num: n)` for an integer.
A call that fills a list in C gives the list as its result: pass `count` or `capacity`, or use the default.
Each result type is a `Sendable` struct. You can call every function from any thread.
The library has no `Float` or `Double` form and no result with a standard deviation: every result is
exact, so there is no note to read. There is no `bulk` or `batch` call in this release.

A rejected call throws `CgtError`. Read `kind`, `field` and `reason` as in the example.
`kind` is `.invalidInput`, `.noValue`, `.nullPointer`, `.panic` or `.unknownError`, and `kind.name` is
the text `INVALID_INPUT`, `NO_VALUE` and so on. `field` names the input that the call rejected.
`code` is the encoded C status: the kind plus 256 times (the place of the input + 1).

## Functions

All operations have the same units and mathematical limits as below.
The Swift call signature follows each heading. There are no `Float` forms, no `bulk` or `batch`
calls, and no C callbacks in this release. No header function is excluded.
Each `###` section below is one line of the function table: its inputs have the units that it says,
and its result has the unit that it says.

Not in this language: thermograph.

### nimProduct

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Swift:** `public func nimProduct(_ a: UInt64, _ b: UInt64) throws -> UInt64`.

### nimSquare

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Swift:** `public func nimSquare(_ a: UInt64) throws -> UInt64`.

### nimPower

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.

**Swift:** `public func nimPower(_ a: UInt64, _ e: UInt64) throws -> UInt64`.

### nimInverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Swift:** `public func nimInverse(_ a: UInt64) throws -> UInt64`.

### nimSqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.

**Swift:** `public func nimSqrt(_ a: UInt64) throws -> UInt64`.

### nimTrace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.

**Swift:** `public func nimTrace(_ a: UInt64) throws -> UInt64`.

### nimOrder

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Swift:** `public func nimOrder(_ a: UInt64) throws -> UInt64`.

### nimDiscreteLog

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`).

**Swift:** `public func nimDiscreteLog(_ base: UInt64, _ a: UInt64) throws -> UInt64`.

### nimIsPrimitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.

**Swift:** `public func nimIsPrimitive(_ a: UInt64) throws -> Bool`.

### nimProduct128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Swift:** `public func nimProduct128(_ a: U128, _ b: U128) throws -> U128`.

### nimSquare128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Swift:** `public func nimSquare128(_ a: U128) throws -> U128`.

### nimPower128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1.

**It fails when:** it never fails.

**Swift:** `public func nimPower128(_ a: U128, _ e: U128) throws -> U128`.

### nimInverse128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Swift:** `public func nimInverse128(_ a: U128) throws -> U128`.

### nimWinningMove

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.

**Swift:** `public func nimWinningMove(_ heaps: [UInt64]) throws -> NimMove`.

### misereNimIsPPosition

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.

**Swift:** `public func misereNimIsPPosition(_ heaps: [UInt64]) throws -> Bool`.

### mooreNimIsPPosition

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `InvalidInput` for `k`.

**Swift:** `public func mooreNimIsPPosition(_ heaps: [UInt64], k: UInt32 = 1) throws -> Bool`.

### staircaseNimWinningMove

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position.

**It fails when:** it never fails.

**Swift:** `public func staircaseNimWinningMove(_ coins: [UInt64]) throws -> NimMove`.

### laskerNimGrundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.

**Swift:** `public func laskerNimGrundy(_ n: UInt64) throws -> UInt64`.

### laskerNimIsPPosition

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.

**Swift:** `public func laskerNimIsPPosition(_ heaps: [UInt64]) throws -> Bool`.

### subtractionGrundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `count`: how many values to give. Entry `n` is the value for a heap of `n` tokens. It can be 0.

**Result:** a list of `UInt32` with the values. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit.

**Swift:** `public func subtractionGrundy(_ moves: [UInt32], count: Int = 64) throws -> [UInt32]`.

### subtractionPeriod

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps.

**Swift:** `public func subtractionPeriod(_ moves: [UInt32]) throws -> Period`.

### octalGrundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `count`: how many values to give. Entry `n` is the value for a heap of `n` tokens. It can be 0.

**Result:** a list of `UInt32` with the values.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192.

**Swift:** `public func octalGrundy(_ code: String, count: Int = 64) throws -> [UInt32]`.

### octalPeriod

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**Inputs:** `code`: the same text as for `octal_grundy`. `count`: how many values to give. A larger count gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

**Swift:** `public func octalPeriod(_ code: String, count: Int = 256) throws -> OctalPeriodResult`.

### hexGrundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `count`: how many values to give. It can be empty.

**Result:** a list of `UInt32` with the values.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

**Swift:** `public func hexGrundy(_ code: String, count: Int = 64) throws -> [UInt32]`.

### birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.

**Swift:** `public func birthday(_ x: Dyadic) throws -> UInt64`.

### simplestBetween

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational.

**Swift:** `public func simplestBetween(lo: Dyadic? = nil, hi: Dyadic? = nil) throws -> Dyadic`.

### signExpansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**Inputs:** `x`: a dyadic rational. `capacity`: the most signs that the call may return. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `capacity` is too short (`InvalidInput` for `out`).

**Swift:** `public func signExpansion(_ x: Dyadic, capacity: Int = 256) throws -> [Int8]`.

### fromSignExpansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational.

**Swift:** `public func fromSignExpansion(_ signs: [Int8]) throws -> Dyadic`.

### canonicalOptions

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.

**Swift:** `public func canonicalOptions(_ x: Dyadic) throws -> Options`.

### blueRedStringValue

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NoValue`).

**Swift:** `public func blueRedStringValue(_ blue: [Bool]) throws -> Dyadic`.

### greenTreeValue

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit.

**Swift:** `public func greenTreeValue(_ parent: [UInt32]) throws -> UInt64`.

### greenGraphValue

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow.

**Swift:** `public func greenGraphValue(_ edges: [UInt32]) throws -> UInt64`.

### wythoffPair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NoValue`).

**Swift:** `public func wythoffPair(_ k: UInt64) throws -> Pair`.

### isWythoffPPosition

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.

**Swift:** `public func isWythoffPPosition(_ a: UInt64, _ b: UInt64) throws -> Bool`.

### wythoffWinningMove

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.

**Swift:** `public func wythoffWinningMove(_ a: UInt64, _ b: UInt64) throws -> Pair`.

### thermographOfNumber

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph` value. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`).

**Swift:** `public func thermographOfNumber(_ x: Dyadic) throws -> Thermograph`.

### mast

**In plain words:** Gives the mean value of a game. Use it to see how much a game is worth on average.

**Inputs:** a `Thermograph` value.

**Result:** the value of the mast, a dyadic rational. It is not a temperature.

**It fails when:** it never fails.

**Swift:** `graph.mast`.

### temperature

**In plain words:** Gives the temperature of a game. This is the point where the two walls meet.

**Inputs:** a `Thermograph` value.

**Result:** the temperature, a dyadic rational. It can be negative.

**It fails when:** it never fails.

**Swift:** `graph.temperature`.

### left

**In plain words:** Gives the points of the left wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph` value.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**Swift:** `graph.left`.

### right

**In plain words:** Gives the points of the right wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph` value.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**Swift:** `graph.right`.

### errorKind

**Swift:** `public func errorKind(_ code: Int32) -> CgtErrorKind`. Decodes a C status to its enum.
The diagnostic has no unit.

### errorKindName

**Swift:** `public func errorKindName(_ code: Int32) -> String`. Gives the C category name for a status, for example `invalid_input`.

### version

**Swift:** `public func version() -> String`. Gives the loaded C library version. No input or unit.

## Release notes

No release yet. The package has not been published. It is for Swift 6 on Linux.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
