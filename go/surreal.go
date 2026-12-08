package cgt

import (
	"math"
	"math/big"
)

// Birthday returns |x| for integers, else floor(|x|)+1+k for x = m/2^k
// in lowest terms. Unit: construction days (signs). Errors: none.
func Birthday(x Dyadic) uint64 {
	magnitude := surrealMagnitude(x)
	if x.exp == 0 {
		return magnitude
	}
	return (magnitude >> x.exp) + 1 + uint64(x.exp)
}

func surrealMagnitude(x Dyadic) uint64 {
	n := big.NewInt(x.num)
	return n.Abs(n).Uint64()
}

func surrealInside(x Dyadic, lo, hi *Dyadic) bool {
	return (lo == nil || lo.Cmp(x) < 0) && (hi == nil || x.Cmp(*hi) < 0)
}

func surrealInteger(lo, hi *Dyadic) (Dyadic, error) {
	if lo != nil && lo.num >= 0 {
		n := lo.Floor()
		if n == math.MaxInt64 {
			return Dyadic{}, dyadicOverflow()
		}
		return DyadicFromInt(n + 1), nil
	}
	if hi == nil {
		return Dyadic{}, dyadicOverflow()
	}
	n := hi.Floor()
	if hi.IsInteger() {
		if n == math.MinInt64 {
			return Dyadic{}, dyadicOverflow()
		}
		n--
	}
	return DyadicFromInt(n), nil
}

// SimplestBetween returns the number of least birthday in the open interval
// lo < x < hi; nil bounds are unbounded. Formula: first zero, then the integer
// nearest zero, then (floor(lo*2^k)+1)/2^k for increasing k. Unit: a pure number.
// Errors: *InvalidInputError named "hi" if lo >= hi; *NoValueError if a
// candidate numerator exceeds int64 or the required exponent exceeds 62.
func SimplestBetween(lo, hi *Dyadic) (Dyadic, error) {
	if lo != nil && hi != nil && lo.Cmp(*hi) >= 0 {
		return Dyadic{}, &InvalidInputError{Name: "hi", Reason: "must be above lo"}
	}
	if surrealInside(Dyadic{}, lo, hi) {
		return Dyadic{}, nil
	}
	integer, err := surrealInteger(lo, hi)
	if err != nil {
		return Dyadic{}, err
	}
	if surrealInside(integer, lo, hi) {
		return integer, nil
	}
	if lo == nil || hi == nil {
		return Dyadic{}, dyadicOverflow()
	}
	for k := uint32(1); k <= MaxDyadicExp; k++ {
		scaled := big.NewInt(lo.num)
		if k >= lo.exp {
			scaled.Lsh(scaled, uint(k-lo.exp))
		} else {
			scaled.Rsh(scaled, uint(lo.exp-k))
		}
		scaled.Add(scaled, big.NewInt(1))
		if !scaled.IsInt64() {
			return Dyadic{}, dyadicOverflow()
		}
		x, err := NewDyadic(scaled.Int64(), k)
		if err != nil {
			return Dyadic{}, dyadicOverflow()
		}
		if x.Cmp(*hi) < 0 {
			return x, nil
		}
	}
	return Dyadic{}, dyadicOverflow()
}

// SignExpansion writes the path of +1 and -1 from zero to x and returns its
// length Birthday(x). Formula: n integer signs, or n+1 initial signs followed
// by the opposite sign and the fractional binary search. Unit: signs.
// Errors: *InvalidInputError named "out" if out is shorter than the birthday;
// no output is changed on error. Only the returned prefix is written.
func SignExpansion(x Dyadic, out []int8) (int, error) {
	length := Birthday(x)
	if length > uint64(math.MaxInt) || length > uint64(len(out)) {
		return 0, &InvalidInputError{Name: "out", Reason: "shorter than the birthday of x"}
	}
	n := int(length)
	sign := int8(1)
	if x.num < 0 {
		sign = -1
	}
	if x.exp == 0 {
		for i := range out[:n] {
			out[i] = sign
		}
		return n, nil
	}
	head := n - int(x.exp)
	for i := range out[:head] {
		out[i] = sign
	}
	out[head] = -sign
	magnitude := surrealMagnitude(x)
	for i := head + 1; i < n; i++ {
		bit := uint(n - i)
		out[i] = -sign
		if (magnitude>>bit)&1 == 1 {
			out[i] = sign
		}
	}
	return n, nil
}

// FromSignExpansion decodes signs by walking from zero: +1 replaces lo, -1
// replaces hi, then x = (lo+hi)/2, lo+1, or hi-1. Unit: a pure number.
// Errors: *InvalidInputError named "signs" if any entry is not +1 or -1,
// checked before arithmetic; *NoValueError if a path value, sum, or halving
// cannot fit Dyadic. An empty expansion is zero.
func FromSignExpansion(signs []int8) (Dyadic, error) {
	for _, s := range signs {
		if s != 1 && s != -1 {
			return Dyadic{}, &InvalidInputError{Name: "signs", Reason: "each entry must be +1 or -1"}
		}
	}
	var lo, hi Dyadic
	var haveLo, haveHi bool
	x := Dyadic{}
	for _, s := range signs {
		if s > 0 {
			lo, haveLo = x, true
		} else {
			hi, haveHi = x, true
		}
		var err error
		switch {
		case haveLo && haveHi:
			x, err = lo.TryAdd(hi)
			if err == nil {
				x, err = x.TryHalf()
			}
		case haveLo:
			x, err = lo.TryAdd(DyadicFromInt(1))
		default:
			x, err = hi.TrySub(DyadicFromInt(1))
		}
		if err != nil {
			return Dyadic{}, err
		}
	}
	return x, nil
}

// CanonicalOptions returns the canonical left and right options, nil when
// absent. Formula: zero has neither; integer n has n-sign(n) toward zero;
// m/2^k with k > 0 has x-1/2^k and x+1/2^k. Unit: pure numbers. Errors: none.
func CanonicalOptions(x Dyadic) (left, right *Dyadic) {
	if x.IsInteger() {
		if x.num > 0 {
			l := DyadicFromInt(x.num - 1)
			return &l, nil
		}
		if x.num < 0 {
			h := DyadicFromInt(x.num + 1)
			return nil, &h
		}
		return nil, nil
	}
	step := Dyadic{num: 1, exp: x.exp}
	l, _ := x.CheckedSub(step)
	h, _ := x.CheckedAdd(step)
	return &l, &h
}
