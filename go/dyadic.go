package cgt

import (
	"math/big"
	"math/bits"
	"strconv"
	"strings"
)

// MaxDyadicExp is the largest exponent k of a denominator 2^k.
const MaxDyadicExp = 62

// Dyadic is a dyadic rational numerator / 2^exponent in lowest terms: the
// numerator is odd or the exponent is 0. The zero value is the number 0.
// Every operation is exact; a result outside the range is an error or a false
// flag, never a rounded value.
type Dyadic struct {
	num int64
	exp uint32
}

func dyadicBad() error {
	return &InvalidInputError{Name: "exp", Reason: "the denominator in lowest terms is above 2^62"}
}

func dyadicOverflow() error {
	return &NoValueError{Reason: "the result or an intermediate value does not fit its type"}
}

// reduceDyadic gives num / 2^exp in lowest terms, or false when it does not fit.
func reduceDyadic(num *big.Int, exp uint32) (Dyadic, bool) {
	if num.Sign() == 0 {
		return Dyadic{}, true
	}
	k := num.TrailingZeroBits()
	if uint(exp) < k {
		k = uint(exp)
	}
	reduced := new(big.Int).Rsh(num, k)
	exp -= uint32(k) //nolint:gosec // k is at most exp, a uint32
	if exp > MaxDyadicExp || !reduced.IsInt64() {
		return Dyadic{}, false
	}
	return Dyadic{num: reduced.Int64(), exp: exp}, true
}

// alignDyadic gives both numerators over the common exponent max(k1, k2).
func alignDyadic(a, b Dyadic) (x, y *big.Int, exp uint32) {
	exp = max(a.exp, b.exp)
	x = new(big.Int).Lsh(big.NewInt(a.num), uint(exp-a.exp))
	y = new(big.Int).Lsh(big.NewInt(b.num), uint(exp-b.exp))
	return x, y, exp
}

// NewDyadic returns num / 2^exp reduced to lowest terms.
// Formula: num / 2^exp; unit: a pure number (exp is a power of two, not a
// denominator). Errors: *InvalidInputError named "exp" if the exponent after
// reduction exceeds 62.
func NewDyadic(num int64, exp uint32) (Dyadic, error) {
	d, ok := reduceDyadic(big.NewInt(num), exp)
	if !ok {
		return Dyadic{}, dyadicBad()
	}
	return d, nil
}

// DyadicFromInt returns the integer n.
// Formula: n / 2^0; unit: a pure number. Errors: none.
func DyadicFromInt(n int64) Dyadic { return Dyadic{num: n} }

// Numerator returns the signed numerator, odd unless the value is an integer.
// Formula: m in m / 2^k; unit: a pure number. Errors: none.
func (d Dyadic) Numerator() int64 { return d.num }

// Exponent returns k of the denominator 2^k, 0 for an integer.
// Formula: k in m / 2^k, in 0..62; unit: a power of two. Errors: none.
func (d Dyadic) Exponent() uint32 { return d.exp }

// IsInteger reports whether the value is an integer.
// Formula: k == 0; unit: a boolean. Errors: none.
func (d Dyadic) IsInteger() bool { return d.exp == 0 }

// Floor returns the largest integer at most the value.
// Formula: floor(m / 2^k), rounding toward negative infinity; unit: a pure
// number. Errors: none.
func (d Dyadic) Floor() int64 { return d.num >> d.exp }

func checkedDyadic(sum *big.Int, exp uint32) (Dyadic, bool) { return reduceDyadic(sum, exp) }

// CheckedAdd returns d + other, or false when the result does not fit.
// Formula: d + other, exact; unit: a pure number. Errors: none; the flag is
// false if the reduced sum has a numerator outside int64.
func (d Dyadic) CheckedAdd(other Dyadic) (Dyadic, bool) {
	a, b, e := alignDyadic(d, other)
	return checkedDyadic(a.Add(a, b), e)
}

// CheckedSub returns d - other, or false when the result does not fit.
// Formula: d - other, exact; unit: a pure number. Errors: none; the flag is
// false if the reduced difference has a numerator outside int64.
func (d Dyadic) CheckedSub(other Dyadic) (Dyadic, bool) {
	a, b, e := alignDyadic(d, other)
	return checkedDyadic(a.Sub(a, b), e)
}

// CheckedNeg returns -d, or false for the integer math.MinInt64.
// Formula: -m / 2^k; unit: a pure number. Errors: none; the flag is false
// when the negated numerator does not fit.
func (d Dyadic) CheckedNeg() (Dyadic, bool) {
	return checkedDyadic(new(big.Int).Neg(big.NewInt(d.num)), d.exp)
}

// CheckedHalf returns d / 2, or false when the exponent would pass 62.
// Formula: m / 2^(k+1) in lowest terms; unit: a pure number. Errors: none;
// the flag is false for an odd numerator at exponent 62.
func (d Dyadic) CheckedHalf() (Dyadic, bool) {
	return checkedDyadic(big.NewInt(d.num), d.exp+1)
}

func tryDyadic(d Dyadic, ok bool) (Dyadic, error) {
	if !ok {
		return Dyadic{}, dyadicOverflow()
	}
	return d, nil
}

// TryAdd returns d + other.
// Formula: d + other, exact; unit: a pure number. Errors: *NoValueError if
// the reduced sum has a numerator outside int64.
func (d Dyadic) TryAdd(other Dyadic) (Dyadic, error) {
	r, ok := d.CheckedAdd(other)
	return tryDyadic(r, ok)
}

// TrySub returns d - other.
// Formula: d - other, exact; unit: a pure number. Errors: *NoValueError if
// the reduced difference has a numerator outside int64.
func (d Dyadic) TrySub(other Dyadic) (Dyadic, error) {
	r, ok := d.CheckedSub(other)
	return tryDyadic(r, ok)
}

// TryNeg returns -d.
// Formula: -m / 2^k; unit: a pure number. Errors: *NoValueError when
// negating the integer math.MinInt64.
func (d Dyadic) TryNeg() (Dyadic, error) {
	r, ok := d.CheckedNeg()
	return tryDyadic(r, ok)
}

// TryHalf returns d / 2.
// Formula: m / 2^(k+1) in lowest terms; unit: a pure number. Errors:
// *NoValueError for an odd numerator at exponent 62.
func (d Dyadic) TryHalf() (Dyadic, error) {
	r, ok := d.CheckedHalf()
	return tryDyadic(r, ok)
}

// Cmp compares d with other and returns -1, 0 or 1.
// Formula: sign(d - other), computed exactly; unit: an integer. Errors: none.
func (d Dyadic) Cmp(other Dyadic) int {
	a, b, _ := alignDyadic(d, other)
	return a.Cmp(b)
}

// String returns n for an integer, else n/d with d = 2^k (the fixture text).
// Formula: m or m/2^k; unit: text. Errors: none.
func (d Dyadic) String() string {
	if d.exp == 0 {
		return strconv.FormatInt(d.num, 10)
	}
	return strconv.FormatInt(d.num, 10) + "/" + strconv.FormatUint(uint64(1)<<d.exp, 10)
}

// ParseDyadic reads n or n/d, n an int64 and d a power of two up to 2^63,
// reduced to lowest terms.
// Formula: n / d; unit: a pure number. Errors: *InvalidInputError named
// "text" when the text has another form, and named "exp" when the exponent in
// lowest terms is above 62.
func ParseDyadic(text string) (Dyadic, error) {
	bad := &InvalidInputError{Name: "text", Reason: "must be n or n/d, d a power of two"}
	numText, denText, found := strings.Cut(text, "/")
	den := uint64(1)
	if found {
		var err error
		if den, err = strconv.ParseUint(strings.TrimPrefix(denText, "+"), 10, 64); err != nil || denText == "+" {
			return Dyadic{}, bad
		}
	}
	num, err := strconv.ParseInt(numText, 10, 64)
	if err != nil || den == 0 || den&(den-1) != 0 {
		return Dyadic{}, bad
	}
	return NewDyadic(num, uint32(bits.TrailingZeros64(den))) //nolint:gosec // at most 63
}
