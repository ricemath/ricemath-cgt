# Go library

`go/` is a pure Go port of every public function of the Rust crate, in package
`cgt`. It uses the standard library only and computes exact integers, nimbers,
booleans and dyadic rationals. It needs neither a Rust library nor cgo.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, errors, dyadic type and fixture helpers | Done |
| 2 | Nim arithmetic | Done |
| 3 | Nim field functions, logarithms and 128-bit nimbers | Done |
| 4 | Nim positions and variants | Done |
| 5 | Subtraction, octal and hexadecimal games | Done |
| 6 | Surreal numbers and Hackenbush | Done |
| 7 | Thermographs and Wythoff's game | Done |
| 8 | User document and checked examples | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-cgt-rust/go`; the package name is `cgt`.
The module is not published. Clone this repository, then add a requirement and
local replacement to your application's `go.mod`, replacing the example path
with the location of your clone:

```go
require github.com/ricemath/ricemath-cgt-rust/go v0.0.0

replace github.com/ricemath/ricemath-cgt-rust/go => /path/to/ricemath-cgt-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-cgt-rust/go"
```

The library's own `go.mod` has no `require` directives and no `go.sum`.
`cgt.Version` is the library version, currently `0.1.0`.

## API

Names below omit the `cgt.` prefix. Nimbers and game values are dimensionless.
Heap sizes and removals count tokens; indices are zero-based. Booleans report
position or presence tests. A trailing `bool` distinguishes an optional result
from a present zero. Fallible functions return an `error` as their last result.

| Rust function | Go function | Results and units |
|---|---|---|
| `nim_product` | `NimProduct` | Product nimber, `uint64` |
| `nim_square` | `NimSquare` | Square nimber, `uint64` |
| `nim_power` | `NimPower` | Power nimber, `uint64`; exponent counts powers |
| `nim_inverse` | `NimInverse` | Inverse nimber, `uint64` |
| `nim_sqrt` | `NimSqrt` | Square-root nimber, `uint64` |
| `nim_trace` | `NimTrace` | GF(2) nimber, 0 or 1 as `uint64` |
| `nim_order` | `NimOrder` | Multiplicative order, exponent count as `uint64` |
| `nim_discrete_log` | `NimDiscreteLog` | Least exponent, `uint64` |
| `nim_is_primitive` | `NimIsPrimitive` | Whether the nimber generates the nonzero field |
| `nim_product_128` | `NimProduct128` | Product nimber, `Uint128` |
| `nim_square_128` | `NimSquare128` | Square nimber, `Uint128` |
| `nim_power_128` | `NimPower128` | Power nimber, `Uint128`; exponent is `Uint128` |
| `nim_inverse_128` | `NimInverse128` | Inverse nimber, `Uint128` |
| `nim_winning_move` | `NimWinningMove` | Heap index `int`, remaining tokens `uint64`, presence `bool` |
| `misere_nim_is_p_position` | `MisereNimIsPPosition` | P-position flag |
| `moore_nim_is_p_position` | `MooreNimIsPPosition` | P-position flag; `k` counts heaps per move |
| `staircase_nim_winning_move` | `StaircaseNimWinningMove` | Step index `int`, coins moved down `uint64`, presence `bool` |
| `lasker_nim_grundy` | `LaskerNimGrundy` | Heap nimber, `uint64`; saturates at the type limit |
| `lasker_nim_is_p_position` | `LaskerNimIsPPosition` | P-position flag, including exact handling of the 65-bit boundary |
| `subtraction_grundy` | `SubtractionGrundy` | Writes Grundy nimbers into `[]uint32`, indexed by heap size |
| `subtraction_period` | `SubtractionPeriod` | Start and period, `int` heap-size steps |
| `octal_grundy` | `OctalGrundy` | Writes Grundy nimbers into `[]uint32`, indexed by heap size |
| `octal_period` | `OctalPeriod` | Writes nimbers; returns start, period, certificate presence and error |
| `hex_grundy` | `HexGrundy` | Writes Grundy nimbers into `[]uint32`, indexed by heap size |
| `birthday` | `Birthday` | Construction days (sign count), `uint64` |
| `simplest_between` | `SimplestBetween` | Dyadic strictly between bounds; `nil` bounds are unbounded |
| `sign_expansion` | `SignExpansion` | Writes `[]int8` signs; returns written count `int` |
| `from_sign_expansion` | `FromSignExpansion` | Dyadic value from signs +1 and -1 |
| `canonical_options` | `CanonicalOptions` | Left and right `*Dyadic`; `nil` means absent independently |
| `blue_red_string_value` | `BlueRedStringValue` | Dyadic game value; `[]bool` is ground-up, true for Blue |
| `green_tree_value` | `GreenTreeValue` | Tree nimber, `uint64`; parents are vertex indices |
| `green_graph_value` | `GreenGraphValue` | Graph nimber, `uint64`; edges are `[][2]uint32` vertex pairs |
| `thermograph_of_number` | `ThermographOfNumber` | Thermograph of a dyadic number |
| `thermograph` | `NewThermograph` | Thermograph from left and right `[]Thermograph` options |
| `wythoff_pair` | `WythoffPair` | Two `uint64` heap sizes in tokens, indexed by `k` |
| `is_wythoff_p_position` | `IsWythoffPPosition` | P-position flag; either heap order |
| `wythoff_winning_move` | `WythoffWinningMove` | Remaining tokens per heap in input order and presence flag |

| Rust type, method or error variant | Go name | Representation or unit |
|---|---|---|
| `u64`, `i64`, `u32`, `i8`, `bool` | `uint64`, `int64`, `uint32`, `int8`, `bool` | Same widths and meanings |
| `usize` | `int` | Slice lengths and indices |
| `u128` | `Uint128` | Unsigned `Hi*2^64 + Lo`, two `uint64` fields |
| `Dyadic` | `Dyadic` | Exact game value `m / 2^k`, `m` an `int64`, reduced `k <= 62` |
| `Dyadic::MAX_EXP` | `MaxDyadicExp` | Maximum reduced denominator exponent, 62 |
| `Dyadic::new` | `NewDyadic` | Numerator and denominator exponent; reduces before checking |
| `Dyadic::from_int` | `DyadicFromInt` | Exact integer game value |
| `Dyadic::numerator`, `exponent` | `Dyadic.Numerator`, `Dyadic.Exponent` | Signed numerator and denominator exponent |
| `Dyadic::is_integer`, `floor` | `Dyadic.IsInteger`, `Dyadic.Floor` | Integer flag and floor toward negative infinity |
| `Dyadic::checked_add`, `checked_sub` | `Dyadic.CheckedAdd`, `Dyadic.CheckedSub` | Exact sum or difference with success flag |
| `Dyadic::checked_neg`, `checked_half` | `Dyadic.CheckedNeg`, `Dyadic.CheckedHalf` | Exact negation or half with success flag |
| `Dyadic::try_add`, `try_sub` | `Dyadic.TryAdd`, `Dyadic.TrySub` | Exact sum or difference with error |
| `Dyadic::try_neg`, `try_half` | `Dyadic.TryNeg`, `Dyadic.TryHalf` | Exact negation or half with error |
| `Ord::cmp` for `Dyadic` | `Dyadic.Cmp` | Exact comparison, -1, 0 or 1 |
| `Display` for `Dyadic` | `Dyadic.String` | Integer `n` or reduced fraction `n/d` |
| `FromStr` for `Dyadic` | `ParseDyadic` | Parses integer or power-of-two fraction text |
| `Thermograph` | `Thermograph` | Mast, temperature and walls; use a constructor |
| `Thermograph::mast`, `temperature` | `Thermograph.Mast`, `Thermograph.Temperature` | Dyadic game-value units |
| `Thermograph::left_wall`, `right_wall` | `Thermograph.LeftWall`, `Thermograph.RightWall` | Independent `[][2]Dyadic` copies of `[temperature, value]` points |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError`, `ErrInvalidInput` | First invalid argument's `Name` and `Reason` |
| `Error::NoValue { reason }` | `*NoValueError`, `ErrNoValue` | Missing or unrepresentable result's `Reason` |

The zero `Dyadic` is 0. `Uint128{}` is the zero nimber. Thermograph walls have
at most 32 points each, from temperature -1 to the meeting temperature; above
that temperature both walls equal the mast. Wall coordinates are exact dyadics.
For a Green tree, ground is vertex 0 and `parent[i-1]` is the parent of vertex `i`.

## Errors

Use `errors.Is(err, cgt.ErrInvalidInput)` or `errors.Is(err, cgt.ErrNoValue)`
to classify an error, including a wrapped error. Use `errors.As` with a
`*cgt.InvalidInputError` or `*cgt.NoValueError` target to read its fields.
The sentinel texts are `invalid input` and `no value`. The concrete error texts
match Rust `Display` exactly:

```text
invalid input {name}: {reason}
no value: {reason}
```

Inputs are checked in argument order. Overflow produces `ErrNoValue`, including
an intermediate value that cannot fit. `Checked` dyadic methods return a false
flag instead. Output slices can contain a computed prefix when a Grundy
calculation returns `ErrNoValue`; invalid sets or codes are rejected before
writing. A missing optional result is successful, represented by a false flag
or a nil pointer as specified above.

## Results

The Go functions follow the steps of the Rust code with corresponding integer
types. Neither API computes floating point results: no rounding or tolerance
is involved. Go's `math/big` supplies exact wide intermediates where needed;
public results retain the Rust bounds. The Go port may allocate.
Examples print exact integers and dyadic text without converting them to floats.

The Go tests replay the same fixture rows as the Rust tests and compare every
output field for equality. These cover the definition route O, the independent
route S, and route X where present (mpmath Wythoff pairs). Property tests add
route P checks. The fixture generators and provenance are described in
[PLAN.md](../PLAN.md) and [PROVENANCE.md](../PROVENANCE.md).

## Tests

The replayed files are `tests/fixtures/exact.tsv`, `tests/data/nim128.tsv`,
`tests/data/nim_log.tsv`, `tests/data/nim_variants.tsv`,
`tests/data/hex_games.tsv` and `tests/data/green_graph.tsv`.
The paths are relative to the repository root. Tests read the existing files;
they do not regenerate or modify them.

Run `nice -n 10 tools/gate.sh` from the repository root. Its Go steps run the
following commands from `go/`, with `GOTOOLCHAIN=local`, `GOPROXY=off`,
`GOWORK=off` and empty `GOFLAGS`. Install Go and the optional lint tools first;
the gate reports unavailable tools as skipped.

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

The formatters must list no files. `golangci-lint` reads
[`go/.golangci.yml`](../go/.golangci.yml). When a C compiler is absent, the gate
uses `CGO_ENABLED=0 go test -count=1 ./...` and the same benchmark command without
the race detector. The pure Go library does not need cgo; the race detector does.
The gate also cross-builds, without running target binaries:

```sh
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The s390x target checks a big-endian build. To run just the examples and document
checks, use `go test -race -run 'Example|Docs' -v ./...` from `go/`.
`TestDocsGoNamesEveryFunction` checks the 37-function port map;
`TestDocsGoHoldsTheExample` checks the code and output blocks below and reports
the document line when output differs.

## Example

The following snippets are the marked bodies of `ExampleBlueRedStringValue`
and `Example_errors` in [go/example_test.go](../go/example_test.go).
Use the `cgt` import above, plus `fmt` and `errors` from the standard library.
The arguments come from the first successful Blue-Red fixture row and the first
`nim_inverse` error row. The other executable examples cover `NimProduct`,
`NimWinningMove` and `SubtractionGrundy` on their first successful fixture rows.

```go
value, err := cgt.BlueRedStringValue([]bool{})
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("blue_red_string_value(empty): %s\n", value)
```

```go
_, err := cgt.NimInverse(0)
fmt.Printf("invalid input: %t\n", errors.Is(err, cgt.ErrInvalidInput))
var detail *cgt.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
blue_red_string_value(empty): 0
invalid input: true
argument: a; reason: the nimber 0 has no inverse
error: invalid input a: the nimber 0 has no inverse
```

## cgo package

The optional package `cgtcgo` calls the Rust code itself through the C library
of `capi/`. Its import path is `github.com/ricemath/ricemath-cgt-rust/go/cgo`.
It needs cgo and a C compiler, and the static library must exist first:

```sh
cargo build --release -p ricemath-cgt-capi
```

The package gives the Rust results through the C library, with the names and
signatures of package `cgt`, for the 25 functions that the C header declares.
The other Rust functions stay in package `cgt`; the package comment of
`go/cgo/doc.go` lists them. Errors are the types of package `cgt`
(`InvalidInputError` with the input name, `NoValueError`). Each call has its
own error record, so calls from many goroutines do not share state. With
`CGO_ENABLED=0` only the package comment is built. The test
`go/cgo/cgtcgo_test.go` checks that both packages give the same value or the
same error on every row of `tests/fixtures/exact.tsv`.

The benchmarks `BenchmarkThermographOfNumberGo`, `BenchmarkThermographOfNumberCgo`,
`BenchmarkBlueRedStringValueGo` and `BenchmarkBlueRedStringValueCgo` compare the
two packages on the first good fixture row of each function. Run them with
`cd go && go test -run '^$' -bench . ./cgo/`.

| Benchmark | ns/op |
|---|---|
| ThermographOfNumber, pure Go | not measured: no Go toolchain on the writing host |
| ThermographOfNumber, cgo | not measured: no Go toolchain on the writing host |
| BlueRedStringValue, pure Go | not measured: no Go toolchain on the writing host |
| BlueRedStringValue, cgo | not measured: no Go toolchain on the writing host |

Which package to choose: use the pure Go package `cgt` by default; it needs no
Rust build, cross-compiles and gives the same results. Use `cgtcgo` only when
you need the results of the Rust code itself and can build the static library.
Each cgo call has a fixed call cost, so measure your own calls first.
