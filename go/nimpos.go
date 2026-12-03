package cgt

import "math"

func nimSum(heaps []uint64) uint64 {
	var s uint64
	for _, h := range heaps {
		s ^= h
	}
	return s
}

// NimWinningMove returns the first heap index and new token count h xor s < h,
// where s is the xor of all heaps. The bool is false for xor zero, including
// empty heaps. Counts are tokens; every uint64 input is valid and no errors occur.
func NimWinningMove(heaps []uint64) (heap int, size uint64, found bool) {
	s := nimSum(heaps)
	for i, h := range heaps {
		if h^s < h {
			return i, h ^ s, true
		}
	}
	return 0, 0, false
}

// MisereNimIsPPosition applies Bouton's rule: odd parity loses for heaps of at
// most one token, otherwise xor zero loses. Counts are tokens; empty heaps
// return false. All uint64 inputs are valid and no errors occur.
func MisereNimIsPPosition(heaps []uint64) bool {
	s := nimSum(heaps)
	for _, h := range heaps {
		if h > 1 {
			return s == 0
		}
	}
	return s == 1
}

// MooreNimIsPPosition tests whether each bit count is divisible by k+1.
// Heap sizes are tokens; k counts heaps per move. Empty heaps return true.
// A zero k gives InvalidInputError named k before any computation.
func MooreNimIsPPosition(heaps []uint64, k uint32) (bool, error) {
	if k == 0 {
		return false, &InvalidInputError{Name: "k", Reason: "k must be at least 1"}
	}
	modulus := uint64(k) + 1
	for b := uint(0); b < 64; b++ {
		var count uint64
		for _, h := range heaps {
			count += (h >> b) & 1
		}
		if count%modulus != 0 {
			return false, nil
		}
	}
	return true, nil
}

// StaircaseNimWinningMove returns the first step index and coin count moved
// down one step that zeros the xor on even indexes. Index zero moves out of play.
// The bool is false for xor zero. Counts are coins; all inputs are valid, with no errors.
func StaircaseNimWinningMove(coins []uint64) (step int, moved uint64, found bool) {
	var s uint64
	for i := 0; i < len(coins); i += 2 {
		s ^= coins[i]
	}
	if s == 0 {
		return 0, 0, false
	}
	for i, c := range coins {
		if i%2 == 0 {
			if t := c ^ s; t < c {
				return i, c - t, true
			}
		} else {
			prev := coins[i-1]
			t := prev ^ s
			if t > prev && t-prev <= c {
				return i, t - prev, true
			}
		}
	}
	return 0, 0, false
}

// LaskerNimGrundy returns the nimber n, n+1, or n-1 for n mod 4 equal to
// 1 or 2, 3, or nonzero 0 respectively; zero maps to zero. n counts tokens.
// The value 2^64 at MaxUint64 saturates to MaxUint64; no errors occur.
func LaskerNimGrundy(n uint64) uint64 {
	switch {
	case n%4 == 3 && n < math.MaxUint64:
		return n + 1
	case n%4 == 0 && n > 0:
		return n - 1
	default:
		return n
	}
}

// LaskerNimIsPPosition tests whether the exact heap nimbers xor to zero,
// including the 65-bit value at MaxUint64. Sizes are tokens; empty heaps
// return true. All uint64 inputs are valid and no errors occur.
func LaskerNimIsPPosition(heaps []uint64) bool {
	var s uint64
	high := false
	for _, h := range heaps {
		if h == math.MaxUint64 {
			high = !high
		} else {
			s ^= LaskerNimGrundy(h)
		}
	}
	return !high && s == 0
}
