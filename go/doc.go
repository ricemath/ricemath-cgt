// Package cgt calculates exact combinatorial game theory results. It is a
// port of the Rust crate ricemath-cgt of the same repository.
//
// The package covers nimber arithmetic, nim positions and variants,
// subtraction and octal games, Wythoff's game, Hackenbush, finite-birthday
// surreal numbers and thermographs. Values are integers, nimbers, booleans and
// dyadic rationals m / 2^k. No result uses floating point.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Types
//
// [Dyadic] is an exact game value m / 2^k. [Uint128] is a 128-bit nimber.
// [Thermograph] holds a mast, a temperature and two walls. Make a
// [Thermograph] with [ThermographOfNumber] or [NewThermograph].
//
// # Errors
//
// A function that can fail returns an error as its last result. The errors
// are [*InvalidInputError] and [*NoValueError]. Use errors.Is with
// [ErrInvalidInput] or [ErrNoValue] to classify an error. Use errors.As to
// read its fields. The error texts are the same as the Display texts of the
// Rust crate.
//
// # Examples
//
// The examples in example_test.go show how to call the functions. The file
// docs/go.md of the repository lists every function.
package cgt
