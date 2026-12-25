# ricemath-cgt for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cgt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cgt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cgt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cgt/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cgt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-cgt/blob/main/cobol/README.md)

`ricemath-cgt` gives exact answers for two-player games with no luck.
It covers nimbers, heap games, surreal numbers, Hackenbush and Wythoff's game.
Call static methods in `com.ricemath.cgt.Cgt`. No third-party Java package is needed.

## Install

Use JDK 22 or later. The package is not on Maven Central yet.

Until then, build it from the source. Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-cgt-capi
mkdir -p target/java/classes
javac --release 22 -d target/java/classes $(find java/src/main/java -name '*.java')
jar --create --file target/java/ricemath-cgt.jar -C target/java/classes .
```

Add the jar to your class path. Tell the loader where the C library is: start Java with
`-Dricemath.cgt.lib=/absolute/path/to/library`, where the library is in `target/release/`.

When the package is on Maven Central, this command installs it. The jar then includes the C library.
Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-cgt</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Kotlin or Groovy):

```gradle
implementation("com.ricemath:ricemath-cgt:0.1.2")
```

Bundled platforms (64-bit):

| OS | Architectures |
|---|---|
| Linux (glibc) | x86_64, aarch64 |
| macOS | x86_64, aarch64 (Apple Silicon) |
| Windows | x86_64 |

Always launch with `--enable-native-access=ALL-UNNAMED` for a class-path application.
The loader tries `-Dricemath.cgt.lib=/absolute/path/to/library`, then
`RICEMATH_CGT_LIB`, then `native/<os>-<arch>/<filename>` inside the jar,
then the system library path. A failed candidate falls through to the next place.
`amd64` maps to `x86_64`, and `arm64` maps to `aarch64`.
The file is `libricemath_cgt_capi.so`, `libricemath_cgt_capi.dylib`, or
`ricemath_cgt_capi.dll`. Extraction uses a private temporary directory for this JVM.
The JVM unloads the library and removes the directory at shutdown.
A missing library error names the platform and the `ricemath.cgt.lib` property.
On another platform, build the matching C library and set that property.

To build locally without Maven downloads, build the C library with
`cargo build --offline --locked --release -j 2 -p ricemath-cgt-capi`.
Stage it under `target/java/resources/native/<os>-<arch>/`, then run
`bash java/pack.sh target/java/resources`. This creates `target/java/ricemath-cgt.jar`.
The offline gate also builds and tests a jar for its host.

The Maven workflow builds all five native platforms, combines them in one jar,
and replays that jar on each runner. A manual run builds and tests only.
Only a `v<version>` tag can publish, through the `maven-central` environment.
The environment needs `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`,
`MAVEN_GPG_KEY` (an armored signing key) and `MAVEN_GPG_PASSPHRASE`.
A version already on Maven Central is skipped. No credentials are part of the jar.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.cgt.Cgt;
import com.ricemath.cgt.CgtException;

public class Example {
    public static void main(String[] args) {
        var move = Cgt.nimWinningMove(new long[]{3, 4, 5});
        System.out.println("heap " + move.heap() + ": " + move.size());
        try {
            Cgt.nimInverse(0);
        } catch (CgtException error) {
            System.out.println(error.kind() + " " + error.field() + ": " + error.reason());
        }
    }
}
```

On Linux, compile and run it with:

```sh
javac --release 22 -cp target/java/ricemath-cgt.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath-cgt.jar:. Example
```

On Windows, use `;` between class path entries. The output is:

```text
heap 0: 1
INVALID_INPUT a: the nimber 0 has no inverse
```

Reduce heap 0 to one token. `found()` is false when no winning move exists.

## Numbers, buffers and errors

`long` stores every unsigned 64-bit value as its bit pattern.
Use `Long.parseUnsignedLong` and `Long.toUnsignedString` for unsigned text.
`int` does the same for 32-bit inputs. `U128(lo, hi)` stores two unsigned halves.
`Dyadic(num, exp)` holds the raw exact fraction `num / 2^exp`. The C library
checks and reduces it when used. Its numerator is signed. Exponents are powers,
not decimal places. Use `new Cgt.Dyadic(n, 0)` for an integer.

Slices are `long[]`, `int[]` or `byte[]`, according to the C element type.
Grundy methods fill the supplied `int[]` buffer, including position 0.
`signExpansion` fills a `byte[]` and returns the number of signs written.
Lengths count elements; heap sizes count tokens; indices start at zero.
An empty array is valid where the mathematical operation permits it.
`null` is allowed only for absent `simplestBetween` bounds.
Returned structs are Java records. `Pair`, `NimMove` and `Period` have a
`found` flag. `Options` has `hasLeft` and `hasRight` flags. Ignore absent fields.
Thermograph walls are immutable lists of `Point(temperature, value)` records.

A rejected C call throws `CgtException`; no status code is returned by an operation.
Read `kind()`, `field()` and `reason()` as in the example. `code()` is the encoded
C diagnostic; `set()` says which numeric details are valid:
bit 1: `expected()`, bit 2: `found()`, bit 4: `index()`,
bit 8: `expectedValue()`, bit 16: `foundValue()`.
Kinds are `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`.
Java null inputs raise `NullPointerException`; embedded NUL in game codes raises
`IllegalArgumentException`. Output buffers are copied back only on success.
Each call closes its own confined arena. Calls from different threads share no
native argument or error memory. Callers must coordinate access to shared Java arrays.

## Functions

All operations have the same units and mathematical limits as below.
The Java call signature follows each heading. There are no C f32/f64 exports
and no C callbacks in this release. No header function is excluded.

Not in this language: thermograph.

### nimProduct

**In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.

**Inputs:** `a` and `b`: nimbers, whole numbers from 0 to 2^64 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Java:** `long nimProduct(long a, long b)`.

### nimSquare

**In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^64 - 1.

**It fails when:** it never fails.

**Java:** `long nimSquare(long a)`.

### nimPower

**In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. `e`: the exponent, a whole number from 0 to 2^64 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1, also when `a` is 0.

**It fails when:** it never fails.

**Java:** `long nimPower(long a, long e)`.

### nimInverse

**In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the nimber `x` with `a` times `x` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Java:** `long nimInverse(long a)`.

### nimSqrt

**In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** the nimber whose nim square is `a`.

**It fails when:** it never fails.

**Java:** `long nimSqrt(long a)`.

### nimTrace

**In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** 0 or 1, as a whole number.

**It fails when:** it never fails.

**Java:** `long nimTrace(long a)`.

### nimOrder

**In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.

**Inputs:** `a`: a nimber from 1 to 2^64 - 1. It has no unit.

**Result:** the smallest exponent `e` above 0 with `a` to the power `e` equal to 1.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Java:** `long nimOrder(long a)`.

### nimDiscreteLog

**In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.

**Inputs:** `base`: a nimber from 1 to 2^64 - 1. `a`: a nimber from 1 to 2^64 - 1. Neither has a unit.

**Result:** the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`.

**It fails when:** `base` or `a` is 0 (`InvalidInput`), or `a` is not a power of `base` (`NoValue`).

**Java:** `long nimDiscreteLog(long base, long a)`.

### nimIsPrimitive

**In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.

**Inputs:** `a`: a nimber from 0 to 2^64 - 1. It has no unit.

**Result:** true or false. The number 0 gives false.

**It fails when:** it never fails.

**Java:** `boolean nimIsPrimitive(long a)`.

### nimProduct128

**In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.

**Inputs:** `a` and `b`: nimbers from 0 to 2^128 - 1. They have no unit.

**Result:** the nim product, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Java:** `U128 nimProduct128(U128 a, U128 b)`.

### nimSquare128

**In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. It has no unit.

**Result:** the nim square, a whole number from 0 to 2^128 - 1.

**It fails when:** it never fails.

**Java:** `U128 nimSquare128(U128 a)`.

### nimPower128

**In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.

**Inputs:** `a`: a nimber from 0 to 2^128 - 1. `e`: the exponent, from 0 to 2^128 - 1. Neither has a unit.

**Result:** the nim power. An exponent of 0 gives 1.

**It fails when:** it never fails.

**Java:** `U128 nimPower128(U128 a, U128 e)`.

### nimInverse128

**In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.

**Inputs:** `a`: a nimber from 1 to 2^128 - 1. It has no unit.

**Result:** the nimber that gives 1 when you multiply it with `a`.

**It fails when:** `a` is 0. The error is `InvalidInput` for `a`.

**Java:** `U128 nimInverse128(U128 a)`.

### nimWinningMove

**In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.

**Inputs:** `heaps`: a list of heap sizes in tokens. Each size is from 0 to 2^64 - 1. The list can have any length.

**Result:** the heap index (from 0) and the new size of that heap, or nothing when you are already in a losing position. The result is not the number of tokens to take.

**It fails when:** it never fails.

**Java:** `NimMove nimWinningMove(long[] heaps)`.

### misereNimIsPPosition

**In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses, and false if not. An empty list gives false.

**It fails when:** it never fails.

**Java:** `boolean misereNimIsPPosition(long[] heaps)`.

### mooreNimIsPPosition

**In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. `k`: how many heaps one move may touch, from 1 to 2^32 - 1.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** `k` is 0. The error is `InvalidInput` for `k`.

**Java:** `boolean mooreNimIsPPosition(long[] heaps, int k)`.

### staircaseNimWinningMove

**In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.

**Inputs:** `coins`: a list of coin counts, each from 0 to 2^64 - 1. Entry `i` is on step `i + 1`. The list can have any length.

**Result:** the index of the step and the number of coins to move, or nothing when you are in a losing position.

**It fails when:** it never fails.

**Java:** `NimMove staircaseNimWinningMove(long[] coins)`.

### laskerNimGrundy

**In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.

**Inputs:** `n`: the heap size in tokens, from 0 to 2^64 - 1.

**Result:** the Grundy value. For the size 2^64 - 1 the true value does not fit, and the result is 2^64 - 1.

**It fails when:** it never fails.

**Java:** `long laskerNimGrundy(long n)`.

### laskerNimIsPPosition

**In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.

**Inputs:** `heaps`: a list of heap sizes in tokens, each from 0 to 2^64 - 1. The list can have any length.

**Result:** true when the player to move loses. An empty list gives true.

**It fails when:** it never fails.

**Java:** `boolean laskerNimIsPPosition(long[] heaps)`.

### subtractionGrundy

**In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled. Each value is at most the length of `set`.

**It fails when:** `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`InvalidInput` for `set`). It also fails with `NoValue` when a value does not fit.

**Java:** `void subtractionGrundy(int[] set_, int[] out)`.

### subtractionPeriod

**In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.

**Inputs:** `set`: the allowed numbers of tokens to remove. The list is not empty, its numbers rise in strict order, and each is from 1 to 64.

**Result:** two whole numbers: where the repeat starts and the length of the repeat, both counted in heap sizes.

**It fails when:** `set` is not valid (`InvalidInput` for `set`). It fails with `NoValue` when the search takes more than 2^24 steps.

**Java:** `Period subtractionPeriod(int[] set_)`.

### octalGrundy

**In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.

**Inputs:** `code`: text that starts with `0.`, then 1 to 32 digits from 0 to 7. The last digit is not 0. `out`: a list to fill. Entry `n` gets the value for a heap of `n` tokens. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`InvalidInput` for `code`). It fails with `NoValue` when a value reaches 8192.

**Java:** `void octalGrundy(String code, int[] out)`.

### octalPeriod

**In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.

**Inputs:** `code`: the same text as for `octal_grundy`. `out`: a list to fill. A longer list gives more proof.

**Result:** the start and the length of the repeat, or nothing when the list is too short to prove a repeat. Nothing does not prove that no repeat exists.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

**Java:** `Period octalPeriod(String code, int[] out)`.

### hexGrundy

**In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.

**Inputs:** `code`: text that starts with `d0.`, where `d0` is one of `0`, `4`, `8` or `c`. Then come 1 to 32 lowercase hexadecimal digits. The last digit is not 0, except that a single `0` is allowed when `d0` is not `0`. `out`: a list to fill. It can be empty.

**Result:** nothing, but `out` is filled.

**It fails when:** the code is not valid (`InvalidInput` for `code`), or a value reaches 8192 (`NoValue`).

**Java:** `void hexGrundy(String code, int[] out)`.

### birthday

**In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.

**Inputs:** `x`: a dyadic rational `m / 2^k`, with `m` a 64-bit signed whole number and `k` from 0 to 62.

**Result:** the birthday, a whole number of days. Zero has birthday 0.

**It fails when:** it never fails.

**Java:** `long birthday(Dyadic x)`.

### simplestBetween

**In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.

**Inputs:** `lo` and `hi`: dyadic rationals, or nothing for no bound. If both exist, `lo` is below `hi`.

**Result:** the number with the smallest birthday that lies strictly between the bounds. With no bounds, the result is 0.

**It fails when:** both bounds exist and `lo` is not below `hi` (`InvalidInput` for `hi`). It fails with `NoValue` when the answer does not fit a dyadic rational.

**Java:** `Dyadic simplestBetween(Dyadic lo, Dyadic hi)`.

### signExpansion

**In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.

**Inputs:** `x`: a dyadic rational. `out`: a list of signs to fill. It needs at least `birthday(x)` places.

**Result:** the count of signs written. The signs are +1 or -1.

**It fails when:** `out` is too short (`InvalidInput` for `out`). Nothing is written then.

**Java:** `int signExpansion(Dyadic x, byte[] out)`.

### fromSignExpansion

**In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.

**Inputs:** `signs`: a list of +1 and -1 values. It can have any length. An empty list means 0.

**Result:** the dyadic rational at the end of the path.

**It fails when:** an entry is not +1 or -1 (`InvalidInput` for `signs`). It fails with `NoValue` when the result does not fit a dyadic rational.

**Java:** `Dyadic fromSignExpansion(byte[] signs)`.

### canonicalOptions

**In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.

**Inputs:** `x`: a dyadic rational.

**Result:** a pair. Each side is a number or nothing. Zero has no options. A whole number has only the option toward zero.

**It fails when:** it never fails.

**Java:** `Options canonicalOptions(Dyadic x)`.

### blueRedStringValue

**In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.

**Inputs:** `blue`: a list of true or false values, from the ground up. True is a blue edge. False is a red edge. The list can be empty.

**Result:** the exact value, a dyadic rational. An empty list gives 0.

**It fails when:** the value does not fit a dyadic rational (`NoValue`).

**Java:** `Dyadic blueRedStringValue(byte[] blue)`.

### greenTreeValue

**In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.

**Inputs:** `parent`: a list with one entry for each edge. Vertex 0 is the ground. Entry `i - 1` is the parent of vertex `i`, and it must be below `i`. There are at most 256 edges.

**Result:** the nimber of the tree. An empty list gives 0.

**It fails when:** a parent index is not below its vertex, or there are more than 256 edges (`InvalidInput` for `parent`). It fails with `NoValue` when a value does not fit.

**Java:** `long greenTreeValue(int[] parent)`.

### greenGraphValue

**In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.

**Inputs:** `edges`: a list of pairs of vertex labels, from 0 to 256. Label 0 is the ground. There are at most 256 edges.

**Result:** the nimber of the drawing. An empty list gives 0.

**It fails when:** there are more than 256 edges or a label is above 256 (`InvalidInput` for `edges`). It fails with `NoValue` on overflow.

**Java:** `long greenGraphValue(int[] edges)`.

### wythoffPair

**In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.

**Inputs:** `k`: the index of the pair, from 0 to 2^64 - 1. It has no unit.

**Result:** two heap sizes in tokens, the smaller first. The index 0 gives (0, 0).

**It fails when:** the larger heap does not fit in 64 bits (`NoValue`).

**Java:** `Pair wythoffPair(long k)`.

### isWythoffPPosition

**In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1. The order does not matter.

**Result:** true when the player to move loses. The position (0, 0) gives true.

**It fails when:** it never fails.

**Java:** `boolean isWythoffPPosition(long a, long b)`.

### wythoffWinningMove

**In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.

**Inputs:** `a` and `b`: the two heap sizes in tokens, each from 0 to 2^64 - 1.

**Result:** the new heap sizes, in the same order as the input. The result is nothing when the position is already losing.

**It fails when:** it never fails.

**Java:** `Pair wythoffWinningMove(long a, long b)`.

### thermographOfNumber

**In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.

**Inputs:** `x`: a dyadic rational.

**Result:** a `Thermograph`. A whole number has temperature -1. Another number `m / 2^k` has temperature -1 / 2^k.

**It fails when:** a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`NoValue`).

**Java:** `Thermograph thermographOfNumber(Dyadic x)`.

### mast

**In plain words:** Gives the mean value of a game. Use it to see how much a game is worth on average.

**Inputs:** a `Thermograph`.

**Result:** the value of the mast, a dyadic rational. It is not a temperature.

**It fails when:** it never fails.

**Java:** `graph.mast()`.

### temperature

**In plain words:** Gives the temperature of a game. This is the point where the two walls meet.

**Inputs:** a `Thermograph`.

**Result:** the temperature, a dyadic rational. It can be negative.

**It fails when:** it never fails.

**Java:** `graph.temperature()`.

### left

**In plain words:** Gives the points of the left wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**Java:** `graph.left()`.

### right

**In plain words:** Gives the points of the right wall. Use it to draw the thermograph.

**Inputs:** a `Thermograph`.

**Result:** a list of pairs (temperature, value). There are at most 32 pairs.

**It fails when:** it never fails.

**Java:** `graph.right()`.

### errorKind

**Java:** `CgtException.Kind errorKind(int code)`. Decodes a C status to its enum.
The diagnostic has no unit.

### errorKindName

**Java:** `String errorKindName(int code)`. Gives the C category name for a diagnostic.

### version

**Java:** `String version()`. Gives the loaded C library version. No input or unit.

## Release notes

### 0.1.2

- Java 22 binding over the C library.
- Exact records, error details and per-call memory ownership.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
