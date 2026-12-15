# cgt, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-cgt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cgt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cgt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cgt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cgt/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cgt/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cgt/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cgt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cgt/blob/main/docs/pages/under-construction.md#vb)

`ricemath-cgt` is a library of exact answers for two-player games with no luck. In these games, two players take turns, and the player who cannot move loses. Think of a pile of coins: each player takes some coins in turn, and the one who takes the last coin wins. The library tells you who wins, which move to play, and what value a position has. It never rounds a result. When the library cannot give an exact answer, it says so and does not guess. Game designers, puzzle makers, students and researchers use it. For example, take three piles of 3, 4 and 5 coins. Call `nim_winning_move` with the list `[3, 4, 5]`. It tells you to reduce the first pile to 1 coin, and then the other player is in a losing position.

This page is for the Go package `cgt` (module `ricemath.com/cgt`). The package is pure Go: it needs no cgo, no C compiler and no other module. It has the same functions as the Rust crate `ricemath-cgt`.

## Install

Go has no release of this module today, and `go get` does not work yet. Build it from a checkout of the repository. Use a Go workspace, so that your module finds the package in the checkout:

```sh
git clone https://github.com/ricemath/ricemath-cgt
cd your-module
go work init . ../ricemath-cgt/go
```

- **Supported versions:** Go 1.24 or later.
- **Supported platforms:** each platform that Go 1.24 supports. The package is pure Go.
- **Import line:** `import cgt "ricemath.com/cgt"`.
- **Check the install:** run `go test ./...` in the folder `ricemath-cgt/go`.

## Quick start

Program 1 gets a result. The value of an empty Blue-Red Hackenbush string is 0:

```go
package main

import (
	"fmt"

	cgt "ricemath.com/cgt"
)

func main() {
	value, err := cgt.BlueRedStringValue([]bool{})
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("blue_red_string_value(empty): %s\n", value)
}
```

```text
blue_red_string_value(empty): 0
```

Program 2 shows an error. The nimber 0 has no inverse, so `NimInverse(0)` gives an error:

```go
package main

import (
	"errors"
	"fmt"

	cgt "ricemath.com/cgt"
)

func main() {
	_, err := cgt.NimInverse(0)
	fmt.Println("invalid input:", errors.Is(err, cgt.ErrInvalidInput))
	var detail *cgt.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Println("error:", err)
}
```

```text
invalid input: true
argument: a; reason: the nimber 0 has no inverse
error: invalid input a: the nimber 0 has no inverse
```

## Functions

Each name in the table links to its section. Nimbers and game values have no unit. Heap sizes count tokens. Indexes start at 0. A trailing `bool` result tells you if an optional result exists. A trailing `error` result tells you if the call failed.

| Name | Use |
|---|---|
| [`NimProduct`](#nimproduct), [`NimSquare`](#nimsquare), [`NimPower`](#nimpower), [`NimInverse`](#niminverse), [`NimSqrt`](#nimsqrt) | Nimber arithmetic |
| [`NimTrace`](#nimtrace), [`NimOrder`](#nimorder), [`NimDiscreteLog`](#nimdiscretelog), [`NimIsPrimitive`](#nimisprimitive) | Nimber field functions |
| [`NimProduct128`](#nimproduct128), [`NimSquare128`](#nimsquare128), [`NimPower128`](#nimpower128), [`NimInverse128`](#niminverse128) | Nimber arithmetic on 128 bits |
| [`NimWinningMove`](#nimwinningmove), [`MisereNimIsPPosition`](#miserenimispposition), [`MooreNimIsPPosition`](#moorenimispposition) | Nim positions |
| [`StaircaseNimWinningMove`](#staircasenimwinningmove), [`LaskerNimGrundy`](#laskernimgrundy), [`LaskerNimIsPPosition`](#laskernimispposition) | Nim variants |
| [`SubtractionGrundy`](#subtractiongrundy), [`SubtractionPeriod`](#subtractionperiod) | Subtraction games |
| [`OctalGrundy`](#octalgrundy), [`OctalPeriod`](#octalperiod), [`HexGrundy`](#hexgrundy) | Octal and hexadecimal games |
| [`Birthday`](#birthday), [`SimplestBetween`](#simplestbetween), [`SignExpansion`](#signexpansion), [`FromSignExpansion`](#fromsignexpansion), [`CanonicalOptions`](#canonicaloptions) | Surreal numbers |
| [`BlueRedStringValue`](#blueredstringvalue), [`GreenTreeValue`](#greentreevalue), [`GreenGraphValue`](#greengraphvalue) | Hackenbush |
| [`WythoffPair`](#wythoffpair), [`IsWythoffPPosition`](#iswythoffpposition), [`WythoffWinningMove`](#wythoffwinningmove) | Wythoff's game |
| [`ThermographOfNumber`](#thermographofnumber), [`NewThermograph`](#newthermograph), [`Thermograph.Mast`](#thermographmast), [`Thermograph.Temperature`](#thermographtemperature), [`Thermograph.LeftWall`](#thermographleftwall), [`Thermograph.RightWall`](#thermographrightwall) | Thermographs |
| [`NewDyadic`](#newdyadic), [`DyadicFromInt`](#dyadicfromint), [`ParseDyadic`](#parsedyadic) | Exact fractions |

### `NimProduct`

- **In plain words:** Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need the nimber product of two values.
- **Call:** `func NimProduct(a, b uint64) uint64`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | none | a nimber | 0 to 2^64 - 1 |
| `b` | `uint64` | none | a nimber | 0 to 2^64 - 1 |

- **Result:** `uint64`: the nim product. It has no unit.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.NimProduct(3, 7))
```

```text
14
```

- **Method:** It splits each number in two halves and multiplies the halves with the nimber rules.

### `NimSquare`

- **In plain words:** Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.
- **Call:** `func NimSquare(a uint64) uint64`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | none | a nimber | 0 to 2^64 - 1 |

- **Result:** `uint64`: the nim square.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.NimSquare(5))
```

```text
7
```

- **Method:** It calls the nim product with the same number twice.

### `NimPower`

- **In plain words:** Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.
- **Call:** `func NimPower(a, e uint64) uint64`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | none | a nimber | 0 to 2^64 - 1 |
| `e` | `uint64` | none | the exponent | 0 to 2^64 - 1 |

- **Result:** `uint64`: the nim power.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.NimPower(3, 5))
```

```text
2
```

- **Method:** It squares and multiplies along the bits of the exponent.

### `NimInverse`

- **In plain words:** Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.
- **Call:** `func NimInverse(a uint64) (uint64, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | none | a nimber | 1 to 2^64 - 1 |

- **Result:** `uint64` and `error`: the inverse nimber `x`, and the error.
- **Errors:** It fails when `a` is 0. The error is `ErrInvalidInput` for `a`. For `InvalidInput`, correct the input that the error names. Test the error with `errors.Is`.
- **Example:**

```go
x, err := cgt.NimInverse(3)
fmt.Println(x, err)
```

```text
2 <nil>
```

- **Method:** It raises `a` to the power 2^64 - 2.

### `NimSqrt`

- **In plain words:** Finds the square root of a nimber. Every nimber has exactly one square root, so you can always ask.
- **Call:** `func NimSqrt(a uint64) uint64`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | none | a nimber | 0 to 2^64 - 1 |

- **Result:** `uint64`: the square root nimber.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.NimSqrt(5))
```

```text
6
```

- **Method:** It raises `a` to the power 2^63, which undoes squaring.

### `NimTrace`

- **In plain words:** Reduces a nimber to a single bit, 0 or 1. Use it when you study the structure of the nimber field.
- **Call:** `func NimTrace(a uint64) uint64`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | none | a nimber | 0 to 2^64 - 1 |

- **Result:** `uint64`: 0 or 1.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.NimTrace(5))
```

```text
0
```

- **Method:** It adds (XOR) the 64 powers `a`, `a` squared, `a` to the power 4, and so on.

### `NimOrder`

- **In plain words:** Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn how large the cycle of a nimber is.
- **Call:** `func NimOrder(a uint64) (uint64, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | none | a nimber | 1 to 2^64 - 1 |

- **Result:** `uint64` and `error`: the smallest exponent `e` above 0 with `a` to the power `e` equal to 1, and the error.
- **Errors:** It fails when `a` is 0. The error is `ErrInvalidInput` for `a`. For `InvalidInput`, correct the input that the error names. Test the error with `errors.Is`.
- **Example:**

```go
order, err := cgt.NimOrder(3)
fmt.Println(order, err)
```

```text
3 <nil>
```

- **Method:** It starts from 2^64 - 1 and removes each prime factor that is not needed.

### `NimDiscreteLog`

- **In plain words:** Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.
- **Call:** `func NimDiscreteLog(base, a uint64) (uint64, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `base` | `uint64` | none | a nimber | 1 to 2^64 - 1 |
| `a` | `uint64` | none | a nimber | 1 to 2^64 - 1 |

- **Result:** `uint64` and `error`: the smallest exponent `e`, 0 or more, with `base` to the power `e` equal to `a`, and the error.
- **Errors:** It fails when `base` or `a` is 0 (`ErrInvalidInput`), or `a` is not a power of `base` (`ErrNoValue`). For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
e, err := cgt.NimDiscreteLog(2, 3)
fmt.Println(e, err)
```

```text
2 <nil>
```

- **Method:** It solves the problem in each small prime part of the group order and joins the parts.

### `NimIsPrimitive`

- **In plain words:** Tells you if a nimber makes all other non-zero nimbers when you take its powers. Use it to find a good base for `nim_discrete_log`.
- **Call:** `func NimIsPrimitive(a uint64) bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | none | a nimber | 0 to 2^64 - 1 |

- **Result:** `bool`: true or false. The number 0 gives false.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.NimIsPrimitive(2))
```

```text
false
```

- **Method:** It checks that the order of `a` is 2^64 - 1.

### `NimProduct128`

- **In plain words:** Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.
- **Call:** `func NimProduct128(a, b Uint128) Uint128`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uint128` | none | a nimber | 0 to 2^128 - 1 |
| `b` | `Uint128` | none | a nimber | 0 to 2^128 - 1 |

- **Result:** `Uint128`: the nim product. The fields are `Hi` (upper 64 bits) and `Lo` (lower 64 bits).
- **Errors:** This function gives no error.
- **Example:**

```go
p := cgt.NimProduct128(cgt.Uint128{Hi: 1}, cgt.Uint128{Lo: 3})
fmt.Println(p.Hi, p.Lo)
```

```text
3 0
```

- **Method:** It splits each number in two 64-bit halves and uses the nimber rules on the halves.

### `NimSquare128`

- **In plain words:** Gives the nim square of a large nimber. Use it when 64 bits are not enough.
- **Call:** `func NimSquare128(a Uint128) Uint128`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uint128` | none | a nimber | 0 to 2^128 - 1 |

- **Result:** `Uint128`: the nim square.
- **Errors:** This function gives no error.
- **Example:**

```go
s := cgt.NimSquare128(cgt.Uint128{Lo: 5})
fmt.Println(s.Hi, s.Lo)
```

```text
0 7
```

- **Method:** It takes the nim product of the number with itself.

### `NimPower128`

- **In plain words:** Raises a large nimber to a power. Use it when 64 bits are not enough.
- **Call:** `func NimPower128(a, e Uint128) Uint128`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uint128` | none | a nimber | 0 to 2^128 - 1 |
| `e` | `Uint128` | none | the exponent | 0 to 2^128 - 1 |

- **Result:** `Uint128`: the nim power.
- **Errors:** This function gives no error.
- **Example:**

```go
p := cgt.NimPower128(cgt.Uint128{Lo: 3}, cgt.Uint128{Lo: 5})
fmt.Println(p.Hi, p.Lo)
```

```text
0 2
```

- **Method:** It squares and multiplies along the bits of the exponent.

### `NimInverse128`

- **In plain words:** Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.
- **Call:** `func NimInverse128(a Uint128) (Uint128, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uint128` | none | a nimber | 1 to 2^128 - 1 |

- **Result:** `Uint128` and `error`: the inverse nimber, and the error.
- **Errors:** It fails when `a` is 0. The error is `ErrInvalidInput` for `a`. For `InvalidInput`, correct the input that the error names. Test the error with `errors.Is`.
- **Example:**

```go
x, err := cgt.NimInverse128(cgt.Uint128{Lo: 3})
fmt.Println(x.Hi, x.Lo, err)
```

```text
0 2 <nil>
```

- **Method:** It raises `a` to the power 2^128 - 2.

### `NimWinningMove`

- **In plain words:** Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.
- **Call:** `func NimWinningMove(heaps []uint64) (heap int, size uint64, found bool)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `heaps` | `[]uint64` | tokens | the heap sizes | each size 0 to 2^64 - 1; any length |

- **Result:** `heap` (`int`, the index from 0), `size` (`uint64`, the new size of that heap) and `found` (`bool`, false in a losing position). It is not the number of tokens to take.
- **Errors:** This function gives no error.
- **Example:**

```go
heap, size, found := cgt.NimWinningMove([]uint64{3, 4, 5})
fmt.Println(heap, size, found)
```

```text
0 1 true
```

- **Method:** It computes the nim sum and finds the first heap that can be reduced to cancel it.

### `MisereNimIsPPosition`

- **In plain words:** Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.
- **Call:** `func MisereNimIsPPosition(heaps []uint64) bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `heaps` | `[]uint64` | tokens | the heap sizes | each size 0 to 2^64 - 1; any length |

- **Result:** `bool`: true when the player to move loses. An empty list gives false.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.MisereNimIsPPosition([]uint64{1, 1, 1}))
```

```text
true
```

- **Method:** It uses Bouton's rule: when all heaps hold at most 1 token, an odd count of 1-heaps loses; if not, a nim sum of 0 loses.

### `MooreNimIsPPosition`

- **In plain words:** Tells you if the player to move loses at Moore's nim. In this game, a move can take tokens from up to `k` heaps at once.
- **Call:** `func MooreNimIsPPosition(heaps []uint64, k uint32) (bool, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `heaps` | `[]uint64` | tokens | the heap sizes | each size 0 to 2^64 - 1; any length |
| `k` | `uint32` | heaps | how many heaps one move may touch | 1 to 2^32 - 1 |

- **Result:** `bool` and `error`: true when the player to move loses, and the error. An empty list gives true.
- **Errors:** It fails when `k` is 0. The error is `ErrInvalidInput` for `k`. For `InvalidInput`, correct the input that the error names. Test the error with `errors.Is`.
- **Example:**

```go
lost, err := cgt.MooreNimIsPPosition([]uint64{1, 2, 3}, 2)
fmt.Println(lost, err)
```

```text
false <nil>
```

- **Method:** It counts the 1-bits in each bit place over all heaps and checks that each count divides by `k + 1`.

### `StaircaseNimWinningMove`

- **In plain words:** Tells you which move wins at staircase nim. In this game, coins sit on steps, and a move takes coins from a step to the step below.
- **Call:** `func StaircaseNimWinningMove(coins []uint64) (step int, moved uint64, found bool)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coins` | `[]uint64` | coins | the coin counts; entry `i` is on step `i + 1` | each count 0 to 2^64 - 1; any length |

- **Result:** `step` (`int`, the index of the step), `moved` (`uint64`, the coins to move) and `found` (`bool`, false in a losing position).
- **Errors:** This function gives no error.
- **Example:**

```go
step, moved, found := cgt.StaircaseNimWinningMove([]uint64{3, 4, 5})
fmt.Println(step, moved, found)
```

```text
1 2 true
```

- **Method:** It computes the nim sum of the coin counts on the odd steps and ignores the even steps.

### `LaskerNimGrundy`

- **In plain words:** Gives the Grundy value of one heap in Lasker's nim. In this game, a move takes tokens from a heap or splits a heap in two.
- **Call:** `func LaskerNimGrundy(n uint64) uint64`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | tokens | the heap size | 0 to 2^64 - 1 |

- **Result:** `uint64`: the Grundy value. For the size 2^64 - 1 the result is 2^64 - 1.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.LaskerNimGrundy(7))
```

```text
8
```

- **Method:** It uses the size modulo 4: the value is `n` for 1 and 2, `n + 1` for 3, and `n - 1` for 0.

### `LaskerNimIsPPosition`

- **In plain words:** Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.
- **Call:** `func LaskerNimIsPPosition(heaps []uint64) bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `heaps` | `[]uint64` | tokens | the heap sizes | each size 0 to 2^64 - 1; any length |

- **Result:** `bool`: true when the player to move loses. An empty list gives true.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.LaskerNimIsPPosition([]uint64{1, 2, 3}))
```

```text
false
```

- **Method:** It checks that the nim sum of the Grundy values of the heaps is 0.

### `SubtractionGrundy`

- **In plain words:** Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.
- **Call:** `func SubtractionGrundy(set, out []uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `set` | `[]uint32` | tokens | the allowed numbers of tokens to remove | not empty; strictly rising; each 1 to 64 |
| `out` | `[]uint32` | none | the list to fill; entry `n` gets the value for a heap of `n` tokens | can be empty |

- **Result:** `error`: nil on success. The list `out` is filled. Each value is at most the length of `set`.
- **Errors:** It fails when `set` is empty, not in strict order, has a repeat, or has a number outside 1 to 64 (`ErrInvalidInput` for `set`). It also fails with `ErrNoValue` when a value does not fit. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
out := make([]uint32, 8)
err := cgt.SubtractionGrundy([]uint32{1, 3, 4}, out)
fmt.Println(out, err)
```

```text
[0 1 0 1 2 3 2 0] <nil>
```

- **Method:** It computes each value as the mex of the values of the heaps that one move reaches.

### `SubtractionPeriod`

- **In plain words:** Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.
- **Call:** `func SubtractionPeriod(set []uint32) (preperiod, periodLength int, failure error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `set` | `[]uint32` | tokens | the allowed numbers of tokens to remove | not empty; strictly rising; each 1 to 64 |

- **Result:** `preperiod` (`int`, where the repeat starts), `periodLength` (`int`, the length of the repeat) and `failure` (`error`). Both numbers count heap sizes.
- **Errors:** It fails when `set` is not valid (`ErrInvalidInput` for `set`). It fails with `ErrNoValue` when the search takes more than 2^24 steps. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
pre, period, err := cgt.SubtractionPeriod([]uint32{1, 3, 4})
fmt.Println(pre, period, err)
```

```text
0 7 <nil>
```

- **Method:** It follows the sequence in a window of fixed width until a window repeats.

### `OctalGrundy`

- **In plain words:** Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.
- **Call:** `func OctalGrundy(code string, out []uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `string` | none | the game code, for example `0.77` | `0.` then 1 to 32 digits from 0 to 7; the last digit is not 0 |
| `out` | `[]uint32` | none | the list to fill; entry `n` gets the value for a heap of `n` tokens | can be empty |

- **Result:** `error`: nil on success. The list `out` is filled.
- **Errors:** It fails when the code has no `0.` start, has a wrong number of digits, has a wrong digit, or ends in 0 (`ErrInvalidInput` for `code`). It fails with `ErrNoValue` when a value reaches 8192. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
out := make([]uint32, 8)
err := cgt.OctalGrundy("0.77", out)
fmt.Println(out, err)
```

```text
[0 1 2 3 1 4 3 2] <nil>
```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `OctalPeriod`

- **In plain words:** Fills in the Grundy values and tells you when they start to repeat, if the list is long enough to prove it. Use it to find the repeat of an octal game.
- **Call:** `func OctalPeriod(code string, out []uint32) (preperiod, periodLength int, found bool, failure error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `string` | none | the game code, as for `octal_grundy` | as for `octal_grundy` |
| `out` | `[]uint32` | none | the list to fill; a longer list gives more proof | can be empty |

- **Result:** `preperiod` (`int`), `periodLength` (`int`), `found` (`bool`, false when the list is too short to prove a repeat) and `failure` (`error`). A false `found` does not prove that no repeat exists.
- **Errors:** It fails when the code is not valid (`ErrInvalidInput` for `code`), or a value reaches 8192 (`ErrNoValue`). For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
out := make([]uint32, 200)
pre, period, found, err := cgt.OctalPeriod("0.77", out)
fmt.Println(pre, period, found, err)
```

```text
71 12 true <nil>
```

- **Method:** It fills the list and looks for the smallest repeat that the octal periodicity theorem proves.

### `HexGrundy`

- **In plain words:** Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.
- **Call:** `func HexGrundy(code string, out []uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `string` | none | the game code, for example `4.7` | `d0.` with `d0` one of `0`, `4`, `8`, `c`, then 1 to 32 lowercase hexadecimal digits; the last digit is not 0, except a single `0` when `d0` is not `0` |
| `out` | `[]uint32` | none | the list to fill; entry `n` gets the value for a heap of `n` tokens | can be empty |

- **Result:** `error`: nil on success. The list `out` is filled.
- **Errors:** It fails when the code is not valid (`ErrInvalidInput` for `code`), or a value reaches 8192 (`ErrNoValue`). For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
out := make([]uint32, 8)
err := cgt.HexGrundy("4.7", out)
fmt.Println(out, err)
```

```text
[0 1 2 1 2 1 2 1] <nil>
```

- **Method:** It computes each value as the mex of the values of the positions that the code allows.

### `Birthday`

- **In plain words:** Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for `sign_expansion`.
- **Call:** `func Birthday(x Dyadic) uint64`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Dyadic` | none | a dyadic rational `m / 2^k` | `m` a 64-bit signed integer; `k` 0 to 62 |

- **Result:** `uint64`: the birthday, a whole number of days. Zero has birthday 0.
- **Errors:** This function gives no error.
- **Example:**

```go
x, _ := cgt.NewDyadic(3, 2)
fmt.Println(cgt.Birthday(x))
```

```text
3
```

- **Method:** An integer has its absolute value as birthday; any other number has the floor of its absolute value, plus 1, plus `k`.

### `SimplestBetween`

- **In plain words:** Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.
- **Call:** `func SimplestBetween(lo, hi *Dyadic) (Dyadic, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lo` | `*Dyadic` | none | the lower bound; `nil` (`undef`) for no bound | below `hi` when both exist |
| `hi` | `*Dyadic` | none | the upper bound; `nil` (`undef`) for no bound | above `lo` when both exist |

- **Result:** `Dyadic` and `error`: the number with the smallest birthday strictly between the bounds, and the error. With no bounds the result is 0.
- **Errors:** It fails when both bounds exist and `lo` is not below `hi` (`ErrInvalidInput` for `hi`). It fails with `ErrNoValue` when the answer does not fit a dyadic rational. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
lo, _ := cgt.NewDyadic(1, 0)
hi, _ := cgt.NewDyadic(2, 0)
x, err := cgt.SimplestBetween(&lo, &hi)
fmt.Println(x, err)
```

```text
3/2 <nil>
```

- **Method:** It searches the integers and then the halves, quarters and so on, until a number lies in the range.

### `SignExpansion`

- **In plain words:** Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.
- **Call:** `func SignExpansion(x Dyadic, out []int8) (int, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Dyadic` | none | a dyadic rational `m / 2^k` | `m` a 64-bit signed integer; `k` 0 to 62 |
| `out` | `[]int8` | none | the list of signs to fill | at least `birthday(x)` places |

- **Result:** `int` and `error`: the count of signs written, and the error. The signs are +1 or -1.
- **Errors:** It fails when `out` is too short (`ErrInvalidInput` for `out`). Nothing is written then. For `InvalidInput`, correct the input that the error names. Test the error with `errors.Is`.
- **Example:**

```go
x, _ := cgt.NewDyadic(3, 2)
out := make([]int8, 8)
n, err := cgt.SignExpansion(x, out)
fmt.Println(out[:n], err)
```

```text
[1 -1 1] <nil>
```

- **Method:** It walks from 0 to `x` in the tree of surreal numbers and records each step.

### `FromSignExpansion`

- **In plain words:** Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.
- **Call:** `func FromSignExpansion(signs []int8) (Dyadic, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `signs` | `[]int8` | none | the path of signs | each +1 or -1; any length; an empty list means 0 |

- **Result:** `Dyadic` and `error`: the dyadic rational at the end of the path, and the error.
- **Errors:** It fails when an entry is not +1 or -1 (`ErrInvalidInput` for `signs`). It fails with `ErrNoValue` when the result does not fit a dyadic rational. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
x, err := cgt.FromSignExpansion([]int8{1, 1, -1})
fmt.Println(x, err)
```

```text
3/2 <nil>
```

- **Method:** It walks from 0 in the tree of surreal numbers and follows each sign.

### `CanonicalOptions`

- **In plain words:** Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.
- **Call:** `func CanonicalOptions(x Dyadic) (left, right *Dyadic)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Dyadic` | none | a dyadic rational `m / 2^k` | `m` a 64-bit signed integer; `k` 0 to 62 |

- **Result:** `left` and `right` (both `*Dyadic`). A `nil` side means no option on that side. Zero has no options. A whole number has only the option toward zero.
- **Errors:** This function gives no error.
- **Example:**

```go
x, _ := cgt.NewDyadic(3, 2)
left, right := cgt.CanonicalOptions(x)
fmt.Println(*left, *right)
```

```text
1/2 1
```

- **Method:** For `m / 2^k` with `k` at least 1, the options are `x` minus `1 / 2^k` and `x` plus `1 / 2^k`.

### `BlueRedStringValue`

- **In plain words:** Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.
- **Call:** `func BlueRedStringValue(blue []bool) (Dyadic, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `blue` | `[]bool` | none | the edges from the ground up; true is blue, false is red | can be empty |

- **Result:** `Dyadic` and `error`: the exact value, and the error. An empty list gives 0.
- **Errors:** It fails when the value does not fit a dyadic rational (`ErrNoValue`). For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
x, err := cgt.BlueRedStringValue([]bool{true, true, false})
fmt.Println(x, err)
```

```text
3/2 <nil>
```

- **Method:** It uses Berlekamp's rule: the first run of one colour counts whole, and each later edge counts half as much as the one before.

### `GreenTreeValue`

- **In plain words:** Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.
- **Call:** `func GreenTreeValue(parent []uint32) (uint64, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `parent` | `[]uint32` | none | one entry for each edge; vertex 0 is the ground; entry `i - 1` is the parent of vertex `i` | each parent is below its vertex; at most 256 edges |

- **Result:** `uint64` and `error`: the nimber of the tree, and the error. An empty list gives 0.
- **Errors:** It fails when a parent index is not below its vertex, or there are more than 256 edges (`ErrInvalidInput` for `parent`). It fails with `ErrNoValue` when a value does not fit. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
v, err := cgt.GreenTreeValue([]uint32{0, 0, 1})
fmt.Println(v, err)
```

```text
3 <nil>
```

- **Method:** It uses the colon principle: the value of a vertex is the nim sum of the values of its children, each plus 1.

### `GreenGraphValue`

- **In plain words:** Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.
- **Call:** `func GreenGraphValue(edges [][2]uint32) (uint64, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `edges` | `[][2]uint32` | none | the edges as pairs of vertex labels; label 0 is the ground | labels 0 to 256; at most 256 edges |

- **Result:** `uint64` and `error`: the nimber of the drawing, and the error. An empty list gives 0.
- **Errors:** It fails when there are more than 256 edges or a label is above 256 (`ErrInvalidInput` for `edges`). It fails with `ErrNoValue` on overflow. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
v, err := cgt.GreenGraphValue([][2]uint32{{0, 1}, {1, 2}, {2, 0}})
fmt.Println(v, err)
```

```text
1 <nil>
```

- **Method:** It finds the bridges of the drawing, fuses the other parts, and uses the colon principle.

### `WythoffPair`

- **In plain words:** Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.
- **Call:** `func WythoffPair(k uint64) (lower, upper uint64, failure error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint64` | none | the index of the pair | 0 to 2^64 - 1 |

- **Result:** `lower` and `upper` (both `uint64`, in tokens, the smaller first) and `failure` (`error`). The index 0 gives (0, 0).
- **Errors:** It fails when the larger heap does not fit in 64 bits (`ErrNoValue`). For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
lower, upper, err := cgt.WythoffPair(2)
fmt.Println(lower, upper, err)
```

```text
3 5 <nil>
```

- **Method:** The smaller heap is `k` times the golden ratio, rounded down. The larger heap is the smaller one plus `k`.

### `IsWythoffPPosition`

- **In plain words:** Tells you if the player to move loses at Wythoff's game. Use it to check a position.
- **Call:** `func IsWythoffPPosition(a, b uint64) bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | tokens | the size of the first heap | 0 to 2^64 - 1 |
| `b` | `uint64` | tokens | the size of the second heap | 0 to 2^64 - 1 |

- **Result:** `bool`: true when the player to move loses. The position (0, 0) gives true.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.IsWythoffPPosition(3, 5))
```

```text
true
```

- **Method:** It checks if the pair is one of the pairs from `wythoff_pair`.

### `WythoffWinningMove`

- **In plain words:** Tells you what heap sizes to leave so that you win at Wythoff's game. A move takes tokens from one heap, or the same number from both.
- **Call:** `func WythoffWinningMove(a, b uint64) (remainingA, remainingB uint64, found bool)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64` | tokens | the size of the first heap | 0 to 2^64 - 1 |
| `b` | `uint64` | tokens | the size of the second heap | 0 to 2^64 - 1 |

- **Result:** `remainingA` and `remainingB` (both `uint64`, the new heap sizes in the order of the input) and `found` (`bool`, false when the position is already losing).
- **Errors:** This function gives no error.
- **Example:**

```go
x, y, found := cgt.WythoffWinningMove(4, 9)
fmt.Println(x, y, found)
```

```text
4 7 true
```

- **Method:** It finds a losing position that one move can reach, and it keeps the most tokens.

### `ThermographOfNumber`

- **In plain words:** Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.
- **Call:** `func ThermographOfNumber(x Dyadic) (Thermograph, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Dyadic` | none | a dyadic rational `m / 2^k` | `m` a 64-bit signed integer; `k` 0 to 62 |

- **Result:** `Thermograph` and `error`.
- **Errors:** It fails when a coordinate does not fit a dyadic rational, or a wall needs more than 32 points (`ErrNoValue`). For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
x, _ := cgt.NewDyadic(3, 2)
g, err := cgt.ThermographOfNumber(x)
fmt.Println(g.Mast(), g.Temperature(), err)
```

```text
3/4 -1/4 <nil>
```

- **Method:** It builds two vertical walls at the value of the number.

### `NewThermograph`

- **In plain words:** Builds the thermograph of a game from the thermographs of its left and right options. Use it to find the mean value and the temperature of a game.
- **Call:** `func NewThermograph(left, right []Thermograph) (Thermograph, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `left` | `[]Thermograph` | none | the thermographs of the Left options | not empty |
| `right` | `[]Thermograph` | none | the thermographs of the Right options | not empty |

- **Result:** `Thermograph` and `error`.
- **Errors:** It fails when a list is empty (`ErrInvalidInput` for `left`, then `right`). It fails with `ErrNoValue` when the game hides a number (for example `{-5 | 5}`), a wall needs more than 32 points, or a value does not fit. For `InvalidInput`, correct the input that the error names. For `NoValue`, use inputs that give a smaller result. Test the error with `errors.Is`.
- **Example:**

```go
zero, _ := cgt.ThermographOfNumber(cgt.DyadicFromInt(0))
g, err := cgt.NewThermograph([]cgt.Thermograph{zero}, []cgt.Thermograph{zero})
fmt.Println(g.Mast(), g.Temperature(), err)
```

```text
0 0 <nil>
```

- **Method:** It takes the best left walls and the best right walls of the options and follows them until they meet.

### `Thermograph.Mast`

- **In plain words:** Gives the mean value of a game. Use it to see how much a game is worth on average.
- **Call:** `func (g Thermograph) Mast() Dyadic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `Thermograph` | none | the thermograph that you ask | none |

- **Result:** `Dyadic`: the mast value.
- **Errors:** This function gives no error.
- **Example:**

```go
x, _ := cgt.NewDyadic(3, 2)
g, _ := cgt.ThermographOfNumber(x)
fmt.Println(g.Mast())
```

```text
3/4
```

- **Method:** It reads the value that is stored in the thermograph.

### `Thermograph.Temperature`

- **In plain words:** Gives the temperature of a game. This is the point where the two walls meet.
- **Call:** `func (g Thermograph) Temperature() Dyadic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `Thermograph` | none | the thermograph that you ask | none |

- **Result:** `Dyadic`: the temperature. It can be negative.
- **Errors:** This function gives no error.
- **Example:**

```go
x, _ := cgt.NewDyadic(3, 2)
g, _ := cgt.ThermographOfNumber(x)
fmt.Println(g.Temperature())
```

```text
-1/4
```

- **Method:** It reads the value that is stored in the thermograph.

### `Thermograph.LeftWall`

- **In plain words:** Gives the points of the left wall. Use it to draw the thermograph.
- **Call:** `func (g Thermograph) LeftWall() [][2]Dyadic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `Thermograph` | none | the thermograph that you ask | none |

- **Result:** `[][2]Dyadic`: the points (temperature, value) of the left wall. There are at most 32 points. The slice is a copy.
- **Errors:** This function gives no error.
- **Example:**

```go
x, _ := cgt.NewDyadic(3, 2)
g, _ := cgt.ThermographOfNumber(x)
fmt.Println(g.LeftWall())
```

```text
[[-1 1] [-1/2 1] [-1/4 3/4]]
```

- **Method:** It reads the points that are stored in the thermograph.

### `Thermograph.RightWall`

- **In plain words:** Gives the points of the right wall. Use it to draw the thermograph.
- **Call:** `func (g Thermograph) RightWall() [][2]Dyadic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `Thermograph` | none | the thermograph that you ask | none |

- **Result:** `[][2]Dyadic`: the points (temperature, value) of the right wall. There are at most 32 points. The slice is a copy.
- **Errors:** This function gives no error.
- **Example:**

```go
x, _ := cgt.NewDyadic(3, 2)
g, _ := cgt.ThermographOfNumber(x)
fmt.Println(g.RightWall())
```

```text
[[-1 0] [-1/4 3/4]]
```

- **Method:** It reads the points that are stored in the thermograph.

### `NewDyadic`

- **In plain words:** Makes an exact fraction `m / 2^k`. Use it to give a number to the surreal and thermograph functions.
- **Call:** `func NewDyadic(num int64, exp uint32) (Dyadic, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `num` | `int64` | none | the top of the fraction | a 64-bit signed integer |
| `exp` | `uint32` | none | the power of 2 below the line | 0 to 62 after the fraction is reduced |

- **Result:** `Dyadic` and `error`: the fraction in lowest terms, and the error.
- **Errors:** It fails when the power is still above 62 after the fraction is reduced (`ErrInvalidInput` for `exp`). For `InvalidInput`, correct the input that the error names. Test the error with `errors.Is`.
- **Example:**

```go
x, err := cgt.NewDyadic(6, 3)
fmt.Println(x, err)
```

```text
3/4 <nil>
```

- **Method:** It removes common factors of 2 until the top is odd or the power is 0.

### `DyadicFromInt`

- **In plain words:** Makes an exact fraction from a whole number. Use it when you have an integer and a function wants a fraction.
- **Call:** `func DyadicFromInt(n int64) Dyadic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int64` | none | the whole number | a 64-bit signed integer |

- **Result:** `Dyadic`: the fraction `n / 1`.
- **Errors:** This function gives no error.
- **Example:**

```go
fmt.Println(cgt.DyadicFromInt(-5))
```

```text
-5
```

- **Method:** It stores `n` with the power 0.

### `ParseDyadic`

- **In plain words:** Reads a dyadic fraction from text such as `3/8` or `5` and gives it in lowest terms. Use it when the fraction comes from a file or from a person.
- **Call:** `func ParseDyadic(text string) (Dyadic, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `string` | none | the fraction as text, `n` or `n/d` | `n` a 64-bit signed integer; `d` a power of 2 up to 2^63 |

- **Result:** `Dyadic` and `error`: the fraction in lowest terms, and the error.
- **Errors:** It fails when the text is not `n` or `n/d` with `d` a power of 2 (`ErrInvalidInput` for `text`), or the power of 2 is still above 62 after the fraction is reduced (`ErrInvalidInput` for `exp`). For `InvalidInput`, correct the input that the error names. Test the error with `errors.Is`.
- **Example:**

```go
x, err := cgt.ParseDyadic("6/8")
fmt.Println(x, err)
```

```text
3/4 <nil>
```

- **Method:** It splits the text at the slash and counts the factors of 2 in the bottom part.

## Errors

A function that can fail returns an `error` as its last result. There are two kinds:

- `ErrInvalidInput`: an input is wrong. The error is a `*cgt.InvalidInputError` with the fields `Name` (the input) and `Reason`. The text is `invalid input {name}: {reason}`.
- `ErrNoValue`: the input is valid, but the exact result does not exist or does not fit the result type. The error is a `*cgt.NoValueError` with the field `Reason`. The text is `no value: {reason}`. An overflow gives `ErrNoValue`.

Test the kind with `errors.Is`. Read the fields with `errors.As`:

```go
if errors.Is(err, cgt.ErrInvalidInput) {
	var detail *cgt.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Println(detail.Name, detail.Reason)
	}
}
```

The functions check the inputs in the order of the arguments, and the first wrong input gives the error. `errors.Is` also works on an error that you wrapped with `fmt.Errorf` and `%w`.

## Number types

| Type | Meaning |
|---|---|
| `uint64` | A nimber, a heap size, an exponent or an index, from 0 to 2^64 - 1. |
| `Uint128` | A nimber from 0 to 2^128 - 1. It is a struct with the fields `Hi` (the upper 64 bits) and `Lo` (the lower 64 bits). |
| `Dyadic` | An exact fraction `m / 2^k` with `m` an `int64` and `k` from 0 to 62, always in lowest terms. Make it with `NewDyadic`, `DyadicFromInt` or `ParseDyadic`. |
| `*Dyadic` | A fraction that can be absent. A `nil` pointer means no bound or no option. |
| `Thermograph` | The mast, the temperature and the two walls of a game. Make it with `ThermographOfNumber` or `NewThermograph`. |

A `Dyadic` has these methods:

| Method | Result |
|---|---|
| `Numerator()`, `Exponent()` | The `m` and the `k` of `m / 2^k`. |
| `IsInteger()` | True when `k` is 0. |
| `Floor()` | The largest whole number that is not above the fraction. |
| `CheckedAdd`, `CheckedSub`, `CheckedNeg`, `CheckedHalf` | The exact result and a `bool`. The `bool` is false when the result does not fit. |
| `TryAdd`, `TrySub`, `TryNeg`, `TryHalf` | The exact result and an `error`. The error is `ErrNoValue` when the result does not fit. |
| `Cmp(other)` | -1, 0 or 1 for below, equal or above. |
| `String()` | `m` for a whole number, and `m/d` with `d` a power of 2 for other fractions. |

## Accuracy

No function uses floating point numbers. Every result is an exact whole number, a yes or no answer or an exact fraction `m / 2^k`. No rounding and no tolerance is involved.

- **What was compared:** every result of the Go code was compared with an exact result from separate Python programs, and for some functions with a high-precision calculation. The comparison checks each output field for equality. Error cases were compared too.
- **Largest error:** 0. Each compared result was equal to the exact result.
- **Limit:** a result that does not fit its type gives an error. It never gives a wrong number.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cgt/blob/main/CHANGELOG.md).

- **Unreleased:** the package has 37 functions. Eleven of them are not in the Rust root: `NimDiscreteLog`, `NimIsPrimitive`, `NimProduct128`, `NimSquare128`, `NimPower128`, `NimInverse128`, `StaircaseNimWinningMove`, `LaskerNimGrundy`, `LaskerNimIsPPosition`, `HexGrundy` and `GreenGraphValue`.
- **Unreleased:** `NewThermograph` gives `ErrNoValue` for a game that hides a number, for example `{-5 | 5}`.
- **0.1.1 (2026-12-08):** the Rust crate `ricemath-cgt` is on crates.io. The Go module has the same version number, but it has no release today. `go get` does not work yet.
- **0.1.0 (2026-12-07):** first release of the Rust crate `ricemath-cgt`. Every result is exact. The library has no dependency.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cgt/issues).

## Technical notes

This part is for people who work on the Go package. A user does not need it.

- The module path is `ricemath.com/cgt` and the package name is `cgt`. `cgt.Version` is the library version, `0.1.2`. The `go.mod` of the module has no `require` line and no `go.sum`. A release is a git tag `go/vX.Y.Z`.
- The Go functions follow the steps of the Rust code, with Go integer types. `math/big` gives exact wide intermediate values where needed. The Go port may allocate.
- When a Grundy calculation returns `ErrNoValue`, the output slice can hold a computed prefix. An invalid set or code is rejected before anything is written. `Checked` methods of `Dyadic` return a false flag, not an error.
- The Go tests replay the same rows as the Rust tests and compare every output field. Property tests add more checks.
- The test `go/pages_test.go` runs each example of this page and compares its output with the block after it. The test `TestReadmeExampleMatches` compares program 1 with `go/example_test.go`.
- The optional package `ricemath.com/cgt/cgo` calls the Rust code through the C library. It needs cgo, a C compiler and the static library of the crate `capi`. Its build tag is `ricemath_capi`. See [docs/go.md](https://github.com/ricemath/ricemath-cgt/blob/main/docs/go.md) for the details of both packages.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cgt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
