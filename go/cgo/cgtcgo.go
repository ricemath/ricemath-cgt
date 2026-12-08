//go:build cgo

package cgtcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_cgt_capi.a -ldl -lpthread -lm
#include <stdlib.h>
#include "ricemath_cgt.h"
*/
import "C"

import (
	"fmt"
	"slices"
	"strings"

	cgt "github.com/ricemath/ricemath-cgt-rust/go"
)

// Input names of the Rust functions by zero-based C argument position.
var (
	namesX    = []string{"x", "out"}
	namesA    = []string{"a", "out"}
	namesAB   = []string{"a", "b", "out"}
	namesHeap = []string{"heaps", "heaps", "out"}
)

// call gives the function its own error record and maps a status to an error.
func call(names []string, f func(*C.rm_cgt_error_detail) C.int32_t) error {
	var d C.rm_cgt_error_detail
	status := f(&d)
	if status == 0 {
		return nil
	}
	kind, pos := int32(status)&0xff, int(int32(status)>>8)-1
	name := C.GoString(&d.field[0])
	if pos >= 0 && pos < len(names) {
		name = names[pos]
	}
	reason := C.GoString(&d.reason[0])
	switch kind {
	case 1: // RM_CGT_INVALID_INPUT
		return &cgt.InvalidInputError{Name: name, Reason: reason}
	case 2: // RM_CGT_NO_VALUE
		return &cgt.NoValueError{Reason: reason}
	}
	return fmt.Errorf("cgtcgo: C library status %d at %q: %s", int32(status), name, reason)
}

// must panics on an error of a call that cannot fail for any argument.
func must(err error) {
	if err != nil {
		panic(err)
	}
}

// ptr gives a non-null pointer to the first element, also for an empty slice.
func ptr[T any](s []T) *T {
	if len(s) == 0 {
		return new(T)
	}
	return &s[0]
}

func toC(x cgt.Dyadic) C.rm_cgt_dyadic {
	return C.rm_cgt_dyadic{num: C.int64_t(x.Numerator()), exp: C.uint32_t(x.Exponent())}
}

func fromC(d C.rm_cgt_dyadic) (cgt.Dyadic, error) {
	return cgt.NewDyadic(int64(d.num), uint32(d.exp))
}

func optC(x *cgt.Dyadic) (hasValue C.int32_t, value C.rm_cgt_dyadic) {
	if x == nil {
		return 0, C.rm_cgt_dyadic{}
	}
	return 1, toC(*x)
}

func optGo(has C.int32_t, d C.rm_cgt_dyadic) *cgt.Dyadic {
	if has == 0 {
		return nil
	}
	v, err := fromC(d)
	must(err)
	return &v
}

// unary and binary run the nimber functions over one or two uint64 arguments.
func unary(names []string, f func(C.uint64_t, *C.uint64_t, *C.rm_cgt_error_detail) C.int32_t, a uint64) (uint64, error) {
	var out C.uint64_t
	err := call(names, func(d *C.rm_cgt_error_detail) C.int32_t { return f(C.uint64_t(a), &out, d) })
	return uint64(out), err
}

func binary(f func(C.uint64_t, C.uint64_t, *C.uint64_t, *C.rm_cgt_error_detail) C.int32_t, a, b uint64) (uint64, error) {
	var out C.uint64_t
	err := call(namesAB, func(d *C.rm_cgt_error_detail) C.int32_t { return f(C.uint64_t(a), C.uint64_t(b), &out, d) })
	return uint64(out), err
}

// ofDyadic runs a function of one dyadic argument with one output.
func ofDyadic[R any](names []string, x cgt.Dyadic, f func(*C.rm_cgt_dyadic, *R, *C.rm_cgt_error_detail) C.int32_t) (R, error) {
	var out R
	cx := toC(x)
	err := call(names, func(d *C.rm_cgt_error_detail) C.int32_t { return f(&cx, &out, d) })
	return out, err
}

func nimResult(v uint64, err error) uint64 {
	must(err)
	return v
}

// NimProduct returns the nim product of a and b.
func NimProduct(a, b uint64) uint64 {
	return nimResult(binary(func(a, b C.uint64_t, o *C.uint64_t, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_nim_product(a, b, o, d)
	}, a, b))
}

// NimSquare returns the nim square of a.
func NimSquare(a uint64) uint64 {
	return nimResult(unary(namesA, func(a C.uint64_t, o *C.uint64_t, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_nim_square(a, o, d)
	}, a))
}

// NimPower returns a to the power e in the nim field.
func NimPower(a, e uint64) uint64 {
	return nimResult(binary(func(a, e C.uint64_t, o *C.uint64_t, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_nim_power(a, e, o, d)
	}, a, e))
}

// NimInverse returns the nim inverse of a.
func NimInverse(a uint64) (uint64, error) {
	return unary(namesA, func(a C.uint64_t, o *C.uint64_t, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_nim_inverse(a, o, d)
	}, a)
}

// NimSqrt returns the nim square root of a.
func NimSqrt(a uint64) uint64 {
	return nimResult(unary(namesA, func(a C.uint64_t, o *C.uint64_t, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_nim_sqrt(a, o, d)
	}, a))
}

// NimTrace returns the nim trace of a, 0 or 1.
func NimTrace(a uint64) uint64 {
	return nimResult(unary(namesA, func(a C.uint64_t, o *C.uint64_t, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_nim_trace(a, o, d)
	}, a))
}

// NimOrder returns the multiplicative order of a.
func NimOrder(a uint64) (uint64, error) {
	return unary(namesA, func(a C.uint64_t, o *C.uint64_t, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_nim_order(a, o, d)
	}, a)
}

func pair(names []string, f func(*C.rm_cgt_pair, *C.rm_cgt_error_detail) C.int32_t) (first, second uint64, found bool, failure error) {
	var out C.rm_cgt_pair
	err := call(names, func(d *C.rm_cgt_error_detail) C.int32_t { return f(&out, d) })
	return uint64(out.a), uint64(out.b), out.found != 0, err
}

// WythoffPair returns the k-th P-position of Wythoff's game.
func WythoffPair(k uint64) (lower, upper uint64, failure error) {
	a, b, _, err := pair([]string{"k", "out"}, func(o *C.rm_cgt_pair, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_wythoff_pair(C.uint64_t(k), o, d)
	})
	return a, b, err
}

// IsWythoffPPosition reports whether (a, b) is a P-position of Wythoff's game.
func IsWythoffPPosition(a, b uint64) bool {
	var out C.int32_t
	must(call(namesAB, func(d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_is_wythoff_p_position(C.uint64_t(a), C.uint64_t(b), &out, d)
	}))
	return out != 0
}

// WythoffWinningMove returns a move to a P-position, if there is one.
func WythoffWinningMove(a, b uint64) (remainingA, remainingB uint64, found bool) {
	x, y, ok, err := pair(namesAB, func(o *C.rm_cgt_pair, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_wythoff_winning_move(C.uint64_t(a), C.uint64_t(b), o, d)
	})
	must(err)
	return x, y, ok
}

// Birthday returns the birthday of x.
func Birthday(x cgt.Dyadic) uint64 {
	v, err := ofDyadic(namesX, x, func(p *C.rm_cgt_dyadic, o *C.uint64_t, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_birthday(p, o, d)
	})
	must(err)
	return uint64(v)
}

// NimWinningMove returns the heap index and the new size of a winning move.
func NimWinningMove(heaps []uint64) (heap int, size uint64, found bool) {
	var out C.rm_cgt_nim_move
	must(call(namesHeap, func(d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_nim_winning_move((*C.uint64_t)(ptr(heaps)), C.size_t(len(heaps)), &out, d)
	}))
	return int(out.heap), uint64(out.size), out.found != 0
}

func heapFlag(heaps []uint64, f func(*C.uint64_t, C.size_t, *C.int32_t, *C.rm_cgt_error_detail) C.int32_t) bool {
	var out C.int32_t
	must(call(namesHeap, func(d *C.rm_cgt_error_detail) C.int32_t {
		return f((*C.uint64_t)(ptr(heaps)), C.size_t(len(heaps)), &out, d)
	}))
	return out != 0
}

// MisereNimIsPPosition reports whether the misere nim position is a P-position.
func MisereNimIsPPosition(heaps []uint64) bool {
	return heapFlag(heaps, func(h *C.uint64_t, n C.size_t, o *C.int32_t, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_misere_nim_is_p_position(h, n, o, d)
	})
}

// MooreNimIsPPosition reports whether the Moore nim position is a P-position.
func MooreNimIsPPosition(heaps []uint64, k uint32) (bool, error) {
	var out C.int32_t
	err := call([]string{"heaps", "heaps", "k", "out"}, func(d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_moore_nim_is_p_position((*C.uint64_t)(ptr(heaps)), C.size_t(len(heaps)), C.uint32_t(k), &out, d)
	})
	return out != 0, err
}

func period(names []string, f func(*C.rm_cgt_period, *C.rm_cgt_error_detail) C.int32_t) (preperiod, periodLength int, found bool, failure error) {
	var out C.rm_cgt_period
	err := call(names, func(d *C.rm_cgt_error_detail) C.int32_t { return f(&out, d) })
	return int(out.start), int(out.period), out.found != 0, err
}

func u32(s []uint32) *C.uint32_t { return (*C.uint32_t)(ptr(s)) }

// SubtractionGrundy fills out with the Grundy values of the subtraction game.
func SubtractionGrundy(set, out []uint32) error {
	return call([]string{"set", "set", "out", "out"}, func(d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_subtraction_grundy(u32(set), C.size_t(len(set)), u32(out), C.size_t(len(out)), d)
	})
}

// SubtractionPeriod returns the start and the period, as package cgt does.
func SubtractionPeriod(set []uint32) (preperiod, periodLength int, failure error) {
	m, p, ok, err := period([]string{"set", "set", "period"}, func(o *C.rm_cgt_period, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_subtraction_period(u32(set), C.size_t(len(set)), o, d)
	})
	if err == nil && !ok {
		err = &cgt.NoValueError{Reason: "no period found"}
	}
	return m, p, err
}

// withCode runs f with the zero-terminated octal code; a NUL is invalid input.
func withCode(code string, f func(*C.char) error) error {
	if strings.IndexByte(code, 0) >= 0 {
		return &cgt.InvalidInputError{Name: "code", Reason: "the code contains a NUL byte"}
	}
	c := make([]C.char, len(code)+1)
	for i := range len(code) {
		c[i] = C.char(code[i])
	}
	return f(&c[0])
}

// OctalGrundy fills out with the Grundy values of an octal game.
func OctalGrundy(code string, out []uint32) error {
	return withCode(code, func(c *C.char) error {
		return call([]string{"code", "out", "out"}, func(d *C.rm_cgt_error_detail) C.int32_t {
			return C.rm_cgt_octal_grundy(c, u32(out), C.size_t(len(out)), d)
		})
	})
}

// OctalPeriod fills out as OctalGrundy and returns the start and the period.
func OctalPeriod(code string, out []uint32) (preperiod, periodLength int, found bool, failure error) {
	var start, per int
	var ok bool
	err := withCode(code, func(c *C.char) (err error) {
		start, per, ok, err = period([]string{"code", "out", "out", "period"}, func(o *C.rm_cgt_period, d *C.rm_cgt_error_detail) C.int32_t {
			return C.rm_cgt_octal_period(c, u32(out), C.size_t(len(out)), o, d)
		})
		return err
	})
	if err != nil {
		return 0, 0, false, err
	}
	return start, per, ok, nil
}

// BlueRedStringValue returns the value of a blue-red Hackenbush string.
func BlueRedStringValue(blue []bool) (cgt.Dyadic, error) {
	var out C.rm_cgt_dyadic
	bytes := make([]C.uint8_t, len(blue))
	for i, b := range blue {
		if b {
			bytes[i] = 1
		}
	}
	err := call([]string{"blue", "blue", "out"}, func(d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_blue_red_string_value(ptr(bytes), C.size_t(len(bytes)), &out, d)
	})
	if err != nil {
		return cgt.Dyadic{}, err
	}
	return fromC(out)
}

// GreenTreeValue returns the nimber of a green Hackenbush tree.
func GreenTreeValue(parent []uint32) (uint64, error) {
	var out C.uint64_t
	err := call([]string{"parent", "parent", "out"}, func(d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_green_tree_value(u32(parent), C.size_t(len(parent)), &out, d)
	})
	return uint64(out), err
}

// SimplestBetween returns the simplest number between the bounds; nil is no bound.
func SimplestBetween(lo, hi *cgt.Dyadic) (cgt.Dyadic, error) {
	hasLo, clo := optC(lo)
	hasHi, chi := optC(hi)
	var out C.rm_cgt_dyadic
	err := call([]string{"lo", "lo", "hi", "hi", "out"}, func(d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_simplest_between(hasLo, &clo, hasHi, &chi, &out, d)
	})
	if err != nil {
		return cgt.Dyadic{}, err
	}
	return fromC(out)
}

// SignExpansion writes the sign expansion of x into out and returns its length.
func SignExpansion(x cgt.Dyadic, out []int8) (int, error) {
	var n C.size_t
	cx := toC(x)
	err := call([]string{"x", "out", "out", "len"}, func(d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_sign_expansion(&cx, (*C.int8_t)(ptr(out)), C.size_t(len(out)), &n, d)
	})
	return int(n), err
}

// FromSignExpansion returns the number with the given sign expansion.
func FromSignExpansion(signs []int8) (cgt.Dyadic, error) {
	var out C.rm_cgt_dyadic
	err := call([]string{"signs", "signs", "out"}, func(d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_from_sign_expansion((*C.int8_t)(ptr(signs)), C.size_t(len(signs)), &out, d)
	})
	if err != nil {
		return cgt.Dyadic{}, err
	}
	return fromC(out)
}

// CanonicalOptions returns the canonical Left and Right options of x.
func CanonicalOptions(x cgt.Dyadic) (left, right *cgt.Dyadic) {
	o, err := ofDyadic(namesX, x, func(p *C.rm_cgt_dyadic, o *C.rm_cgt_options, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_canonical_options(p, o, d)
	})
	must(err)
	return optGo(o.has_left, o.left), optGo(o.has_right, o.right)
}

// Thermograph is the thermograph of a game: a mast, a temperature and two walls.
type Thermograph struct {
	mast, temp  cgt.Dyadic
	left, right [][2]cgt.Dyadic
}

// Mast returns the mast value.
func (g *Thermograph) Mast() cgt.Dyadic { return g.mast }

// Temperature returns the temperature.
func (g *Thermograph) Temperature() cgt.Dyadic { return g.temp }

// LeftWall returns a copy of the Left wall points [temperature, value].
func (g *Thermograph) LeftWall() [][2]cgt.Dyadic { return slices.Clone(g.left) }

// RightWall returns a copy of the Right wall points [temperature, value].
func (g *Thermograph) RightWall() [][2]cgt.Dyadic { return slices.Clone(g.right) }

func wall(points *[32][2]C.rm_cgt_dyadic, n C.size_t) ([][2]cgt.Dyadic, error) {
	if int(n) > len(points) {
		return nil, &cgt.NoValueError{Reason: "wall longer than the C record"}
	}
	out := make([][2]cgt.Dyadic, n)
	for i := range out {
		for j := range out[i] {
			v, err := fromC(points[i][j])
			if err != nil {
				return nil, err
			}
			out[i][j] = v
		}
	}
	return out, nil
}

// ThermographOfNumber returns the thermograph of the number x.
func ThermographOfNumber(x cgt.Dyadic) (Thermograph, error) {
	t, err := ofDyadic(namesX, x, func(p *C.rm_cgt_dyadic, o *C.rm_cgt_thermograph, d *C.rm_cgt_error_detail) C.int32_t {
		return C.rm_cgt_thermograph_of_number(p, o, d)
	})
	if err != nil {
		return Thermograph{}, err
	}
	var g Thermograph
	if g.mast, err = fromC(t.mast); err != nil {
		return Thermograph{}, err
	}
	if g.temp, err = fromC(t.temperature); err != nil {
		return Thermograph{}, err
	}
	if g.left, err = wall(&t.left, t.left_len); err != nil {
		return Thermograph{}, err
	}
	if g.right, err = wall(&t.right, t.right_len); err != nil {
		return Thermograph{}, err
	}
	return g, nil
}
