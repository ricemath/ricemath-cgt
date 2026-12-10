# cgt

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/cgt.svg)](https://pkg.go.dev/ricemath.com/cgt)

This package calculates exact combinatorial game theory results: nimber arithmetic, nim positions and variants, subtraction and octal games, Wythoff's game, Hackenbush, surreal numbers and thermographs. It is a port of the Rust crate ricemath-cgt of the same repository.

## Install

```sh
go get ricemath.com/cgt@latest
```

Use Go 1.24 or later. The package is pure Go. It needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `NimProduct`, `NimSquare`, `NimPower`, `NimInverse`, `NimSqrt` | Nimber arithmetic |
| `NimTrace`, `NimOrder`, `NimDiscreteLog`, `NimIsPrimitive` | Nimber field functions |
| `NimProduct128`, `NimSquare128`, `NimPower128`, `NimInverse128` | Nimber arithmetic on `Uint128` |
| `NimWinningMove`, `MisereNimIsPPosition`, `MooreNimIsPPosition` | Nim positions |
| `StaircaseNimWinningMove`, `LaskerNimGrundy`, `LaskerNimIsPPosition` | Nim variants |
| `SubtractionGrundy`, `SubtractionPeriod` | Subtraction games |
| `OctalGrundy`, `OctalPeriod`, `HexGrundy` | Octal and hexadecimal games |
| `Birthday`, `SimplestBetween`, `SignExpansion`, `FromSignExpansion`, `CanonicalOptions` | Surreal numbers |
| `BlueRedStringValue`, `GreenTreeValue`, `GreenGraphValue` | Hackenbush |
| `ThermographOfNumber`, `NewThermograph` | Thermographs |
| `WythoffPair`, `IsWythoffPPosition`, `WythoffWinningMove` | Wythoff's game |
| `Dyadic`, `NewDyadic`, `DyadicFromInt`, `ParseDyadic` | Exact dyadic game values |
| `Uint128` | Unsigned 128-bit nimber |
| `Thermograph` | Mast, temperature and walls |

## Errors

A function that can fail returns an `error` as its last result. Use `errors.Is(err, cgt.ErrInvalidInput)` or `errors.Is(err, cgt.ErrNoValue)` to classify an error. Use `errors.As` with a `*cgt.InvalidInputError` or `*cgt.NoValueError` target to read its fields. The texts are `invalid input {name}: {reason}` and `no value: {reason}`. Overflow gives `ErrNoValue`.

## Accuracy

No function uses floating point, so no rounding or tolerance is involved. The Go tests replay the same fixture rows as the Rust tests. They compare every output field for equality.

## Versions

A release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. A v0 version makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/cgt
- https://github.com/ricemath/ricemath-cgt/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
