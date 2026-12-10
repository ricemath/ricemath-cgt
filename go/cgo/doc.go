// Package cgtcgo is an optional cgo package that calls the Rust code itself
// through the C library of the `capi/` crate.
//
// It needs cgo, a C compiler and the static library
// `target/release/libricemath_cgt_capi.a`, which `cargo build --release -p
// ricemath-cgt-capi` builds. Without cgo (`CGO_ENABLED=0`) only this comment is
// built. The pure Go package `cgt` is the default: it needs neither Rust nor
// cgo and gives the same results.
//
// The package is for tests in a clone of this repository. It needs the build
// tag `ricemath_capi`. Build the C library first (`cargo build --release` of
// the capi crate, as tools/gate.sh does). Then run `go test -tags
// ricemath_capi ./cgo/...` in go/. It does not work from the module cache.
//
// The package has the names and signatures of package `cgt` for the 25
// functions that the C header declares: NimProduct, NimSquare, NimPower,
// NimInverse, NimSqrt, NimTrace, NimOrder, WythoffPair, IsWythoffPPosition,
// WythoffWinningMove, Birthday, NimWinningMove, MisereNimIsPPosition,
// MooreNimIsPPosition, SubtractionGrundy, SubtractionPeriod, OctalGrundy,
// OctalPeriod, BlueRedStringValue, GreenTreeValue, SimplestBetween,
// SignExpansion, FromSignExpansion, CanonicalOptions and ThermographOfNumber.
// Dyadic values and errors are the types of package `cgt`. ThermographOfNumber
// returns the type Thermograph of this package, with the same methods.
// A function whose C call cannot fail has the signature of `cgt` without an
// error; it panics if the C library reports one, which valid calls never do.
//
// These Rust functions have no C function and stay in package `cgt` only:
// nim_discrete_log, nim_is_primitive, nim_product_128, nim_square_128,
// nim_power_128, nim_inverse_128, staircase_nim_winning_move, lasker_nim_grundy,
// lasker_nim_is_p_position, hex_grundy, green_graph_value and thermograph.
package cgtcgo
