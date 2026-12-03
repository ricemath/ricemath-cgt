package cgt

import (
	"math/bits"
	"sort"
)

var nimPrimes = [...]uint64{3, 5, 17, 257, 641, 65537, 6700417}

// NimSqrt returns the unique nim square root a^(2^63), using 63 squarings.
// Input and output are dimensionless; every uint64 is valid, with no errors.
func NimSqrt(a uint64) uint64 {
	root := a
	for i := 0; i < 63; i++ {
		root = NimSquare(root)
	}
	return root
}

// NimTrace returns a XOR a^2 XOR ... XOR a^(2^63) in GF(2).
// Input and output are dimensionless; every uint64 is valid, with no errors.
func NimTrace(a uint64) uint64 {
	term, trace := a, a
	for i := 1; i < 64; i++ {
		term = NimSquare(term)
		trace ^= term
	}
	return trace
}

// NimOrder returns the least positive n such that the nim power a^n = 1.
// The dimensionless result divides 2^64 - 1; zero gives InvalidInputError "a".
func NimOrder(a uint64) (uint64, error) {
	if a == 0 {
		return 0, &InvalidInputError{Name: "a", Reason: "the nimber 0 has no multiplicative order"}
	}
	order := ^uint64(0)
	for _, prime := range nimPrimes {
		for order%prime == 0 && NimPower(a, order/prime) == 1 {
			order /= prime
		}
	}
	return order, nil
}

// NimDiscreteLog returns the least e >= 0 with nim power base^e = a.
// All values are dimensionless. Zero gives InvalidInputError (base before a);
// a target outside the base subgroup gives NoValueError.
func NimDiscreteLog(base, a uint64) (uint64, error) {
	if base == 0 {
		return 0, &InvalidInputError{Name: "base", Reason: "the logarithm base must be nonzero"}
	}
	if a == 0 {
		return 0, &InvalidInputError{Name: "a", Reason: "the logarithm target must be nonzero"}
	}
	order, err := NimOrder(base)
	if err != nil {
		return 0, err
	}
	exponent := uint64(0)
	for _, prime := range nimPrimes {
		if order%prime != 0 {
			continue
		}
		cofactor := order / prime
		residue, ok := nimPrimeLog(NimPower(base, cofactor), NimPower(a, cofactor), prime)
		if !ok {
			return 0, &NoValueError{Reason: "the target is outside the base subgroup"}
		}
		inverse := nimModularPower(cofactor%prime, prime-2, prime)
		// Exact 128-bit CRT term and sum, reduced by the 64-bit order.
		// Each prime is at most 6700417, so the term fits 128 bits;
		// its high limb is below order, as required by bits.Div64.
		hi, lo := bits.Mul64(residue, cofactor)
		carryHi, lo := bits.Mul64(lo, inverse)
		hi = uint64(hi*inverse) + carryHi
		lo, carry := bits.Add64(lo, exponent, 0)
		hi += carry
		_, exponent = bits.Div64(hi, lo, order)
	}
	if NimPower(base, exponent) != a {
		return 0, &NoValueError{Reason: "the target is outside the base subgroup"}
	}
	return exponent, nil
}

func nimModularPower(base, exponent, modulus uint64) uint64 {
	value := uint64(1)
	for exponent > 0 {
		if exponent&1 != 0 {
			value = value * base % modulus
		}
		base = base * base % modulus
		exponent >>= 1
	}
	return value
}

func nimPrimeLog(base, a, prime uint64) (uint64, bool) {
	width := uint64(1)
	for width*width < prime {
		width++
	}
	var storage [2589]struct{ value, exponent uint64 }
	babies := storage[:int(width)]
	value := uint64(1)
	for i := range babies {
		babies[i].value = value
		babies[i].exponent = uint64(i)
		value = NimProduct(value, base)
	}
	sort.Slice(babies, func(i, j int) bool { return babies[i].value < babies[j].value })
	step := NimPower(base, prime-width%prime)
	giant := a
	for i := uint64(0); i < width; i++ {
		at := sort.Search(len(babies), func(j int) bool { return babies[j].value >= giant })
		if at < len(babies) && babies[at].value == giant {
			return (i*width + babies[at].exponent) % prime, true
		}
		giant = NimProduct(giant, step)
	}
	return 0, false
}

// NimIsPrimitive reports whether a generates every nonzero nimber below 2^64.
// The input is dimensionless; zero returns false, with no errors.
func NimIsPrimitive(a uint64) bool {
	order, err := NimOrder(a)
	return err == nil && order == ^uint64(0)
}

// Uint128 represents the dimensionless unsigned integer Hi*2^64 + Lo.
// Its zero value is zero; all bit patterns are valid nimbers below 2^128.
type Uint128 struct{ Hi, Lo uint64 }

// NimProduct128 returns a (x) b for nimbers below 2^128, with unit 1.
// Inputs and output are dimensionless; no errors.
func NimProduct128(a, b Uint128) Uint128 {
	lo := NimProduct(a.Lo, b.Lo)
	hi := NimProduct(a.Hi, b.Hi)
	mid := NimProduct(a.Lo^a.Hi, b.Lo^b.Hi)
	return Uint128{Hi: mid ^ lo, Lo: lo ^ NimProduct(hi, 1<<63)}
}

// NimSquare128 returns the nim square a (x) a below 2^128.
// Input and output are dimensionless; no errors.
func NimSquare128(a Uint128) Uint128 {
	hi := NimSquare(a.Hi)
	return Uint128{Hi: hi, Lo: NimSquare(a.Lo) ^ NimProduct(hi, 1<<63)}
}

// NimPower128 returns the nim power a^e, with 0^0 = 1.
// The nimber and unsigned integer exponent are dimensionless; no errors.
func NimPower128(a, e Uint128) Uint128 {
	base, value := a, Uint128{Lo: 1}
	for e != (Uint128{}) {
		if e.Lo&1 != 0 {
			value = NimProduct128(value, base)
		}
		base = NimSquare128(base)
		e = Uint128{Hi: e.Hi >> 1, Lo: e.Lo>>1 | e.Hi<<63}
	}
	return value
}

// NimInverse128 returns the nim inverse 1/a = a^(2^128 - 2).
// Values are dimensionless; zero gives InvalidInputError with Name "a".
func NimInverse128(a Uint128) (Uint128, error) {
	if a == (Uint128{}) {
		return Uint128{}, &InvalidInputError{Name: "a", Reason: "the nimber 0 has no inverse"}
	}
	return NimPower128(a, Uint128{Hi: ^uint64(0), Lo: ^uint64(0) - 1}), nil
}
