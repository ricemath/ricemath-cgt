package cgt

import (
	"math"
	"strings"
)

// OctalGrundy fills out[n] with mex of reachable nimbers for a heap of n tokens.
// Code is 0. followed by 1 to 32 octal digits ending nonzero; move bits 1, 2,
// and 4 leave zero, one, or two heaps. Empty output is valid. InvalidInputError
// named code precedes output writes; NoValueError means a nimber reaches 8192
// (a computed prefix may remain).
func OctalGrundy(code string, out []uint32) error {
	digits, e := parseOctalCode(code)
	if e != nil {
		return e
	}
	return fillGameGrundy(0, digits, out)
}

// OctalPeriod fills out as OctalGrundy, then returns the smallest period p and
// smallest start n0 satisfying 2*n0+p+t <= len(out), where t is the digit count.
// Both indexes count tokens. The bool is false without a certificate. Errors
// are those of OctalGrundy, or NoValueError on certificate arithmetic overflow.
func OctalPeriod(code string, out []uint32) (preperiod, periodLength int, found bool, failure error) {
	digits, e := parseOctalCode(code)
	if e != nil {
		return 0, 0, false, e
	}
	if e := fillGameGrundy(0, digits, out); e != nil {
		return 0, 0, false, e
	}
	for p := 1; p < len(out); p++ {
		start := 0
		for n := len(out) - p - 1; n >= 0; n-- {
			if out[n] != out[n+p] {
				start = n + 1
				break
			}
		}
		if start > (math.MaxInt-p-len(digits))/2 {
			return 0, 0, false, &NoValueError{Reason: "arithmetic overflow"}
		}
		if 2*start+p+len(digits) <= len(out) {
			return start, p, true, nil
		}
	}
	return 0, 0, false, nil
}

func parseOctalCode(code string) ([]uint8, error) {
	text, ok := strings.CutPrefix(code, "0.")
	if !ok {
		return nil, &InvalidInputError{Name: "code", Reason: "expected prefix 0."}
	}
	return parseGameDigits(text, 7, false, "expected 1 to 32 octal digits ending nonzero")
}

func parseGameDigits(text string, limit uint8, zero bool, reason string) ([]uint8, error) {
	invalid := &InvalidInputError{Name: "code", Reason: reason}
	if text == "" || len(text) > 32 || (strings.HasSuffix(text, "0") && (text != "0" || !zero)) {
		return nil, invalid
	}
	var digits [32]uint8
	for i := range len(text) {
		d := text[i]
		switch {
		case d >= '0' && d <= '9':
			d -= '0'
		case d >= 'a' && d <= 'f':
			d = d - 'a' + 10
		default:
			return nil, invalid
		}
		if d > limit {
			return nil, invalid
		}
		digits[i] = d
	}
	return digits[:len(text)], nil
}

func markGameValue(seen *[128]uint64, value uint32) error {
	if value >= 8192 {
		return &NoValueError{Reason: "arithmetic overflow"}
	}
	seen[value/64] |= uint64(1) << (value % 64)
	return nil
}

func markGameSplits(out []uint32, n int, digit uint8, seen *[128]uint64) error {
	if digit&4 != 0 {
		for a := 1; a <= n/2; a++ {
			if e := markGameValue(seen, out[a]^out[n-a]); e != nil {
				return e
			}
		}
	}
	if digit&8 != 0 {
		for a := 1; a <= n/3; a++ {
			for b := a; b <= (n-a)/2; b++ {
				if e := markGameValue(seen, out[a]^out[b]^out[n-a-b]); e != nil {
					return e
				}
			}
		}
	}
	return nil
}

func markGameRemoval(out []uint32, n int, digit uint8, seen *[128]uint64) error {
	if digit&1 != 0 && n == 0 {
		if e := markGameValue(seen, 0); e != nil {
			return e
		}
	}
	if digit&2 != 0 && n >= 1 {
		if e := markGameValue(seen, out[n]); e != nil {
			return e
		}
	}
	return markGameSplits(out, n, digit, seen)
}

func fillGameGrundy(initial uint8, digits []uint8, out []uint32) error {
	for n := range out {
		var seen [128]uint64
		if e := markGameSplits(out, n, initial, &seen); e != nil {
			return e
		}
		for j, d := range digits {
			if j >= n {
				break
			}
			if e := markGameRemoval(out, n-j-1, d, &seen); e != nil {
				return e
			}
		}
		value := uint32(8192)
		for w, v := range &seen {
			if v != math.MaxUint64 {
				value = uint32(w) * 64
				for v&1 != 0 {
					value++
					v >>= 1
				}
				break
			}
		}
		if value == 8192 {
			return &NoValueError{Reason: "the Grundy value is at least 8192"}
		}
		out[n] = value
	}
	return nil
}

// HexGrundy fills out[n] by the mex recursion for heaps of n tokens. Code is
// d0. followed by 1 to 32 lowercase hex digits; d0 is 0, 4, 8, or c. Bits 1,
// 2, 4, 8 leave zero through three heaps; d0 permits splits without taking.
// The last digit must be nonzero, except single 0 with nonzero d0. Empty output
// is valid. InvalidInputError named code leaves output unchanged; NoValueError
// means a nimber reaches 8192 and may leave a computed prefix.
func HexGrundy(code string, out []uint32) error {
	prefix, text, ok := strings.Cut(code, ".")
	if !ok {
		return &InvalidInputError{Name: "code", Reason: "expected hexadecimal code d0.digits"}
	}
	var initial uint8
	switch prefix {
	case "0":
		initial = 0
	case "4":
		initial = 4
	case "8":
		initial = 8
	case "c":
		initial = 12
	default:
		return &InvalidInputError{Name: "code", Reason: "expected initial digit 0, 4, 8 or c"}
	}
	digits, e := parseGameDigits(text, 15, initial != 0, "expected 1 to 32 hexadecimal digits ending nonzero")
	if e != nil {
		return e
	}
	return fillGameGrundy(initial, digits, out)
}
