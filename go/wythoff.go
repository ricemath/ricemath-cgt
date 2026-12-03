package cgt

import (
	"math"
	"math/big"
	"math/bits"
)

// Newton iteration starts at 3*v, above sqrt(5)*v. Integer quotients and
// final corrections give floor(sqrt(5*v*v)) without floating point.
func wythoffRoot(v uint64) *big.Int {
	n := new(big.Int).SetUint64(v)
	square := new(big.Int).Mul(n, n)
	square.Mul(square, big.NewInt(5))
	root := new(big.Int).Mul(n, big.NewInt(3))
	if v == 0 {
		return root
	}
	for {
		next := new(big.Int).Quo(square, root)
		next.Add(next, root).Rsh(next, 1)
		if next.Cmp(root) >= 0 {
			break
		}
		root = next
	}
	one := big.NewInt(1)
	for root.Cmp(new(big.Int).Quo(square, root)) > 0 {
		root.Sub(root, one)
	}
	for {
		next := new(big.Int).Add(root, one)
		if next.Cmp(new(big.Int).Quo(square, next)) > 0 {
			return root
		}
		root = next
	}
}

// WythoffPair returns a=floor(k*phi), b=a+k, where phi=(1+sqrt(5))/2.
// k is a dimensionless index; outputs count tokens. Errors: *NoValueError
// when a or b exceeds uint64. All uint64 indexes, including zero, are valid.
func WythoffPair(k uint64) (lower, upper uint64, failure error) {
	a := wythoffRoot(k)
	a.Add(a, new(big.Int).SetUint64(k)).Rsh(a, 1)
	b := new(big.Int).Add(a, new(big.Int).SetUint64(k))
	if !a.IsUint64() || !b.IsUint64() {
		return 0, 0, dyadicOverflow()
	}
	return a.Uint64(), b.Uint64(), nil
}

// IsWythoffPPosition tests min(a,b)=floor((max(a,b)-min(a,b))*phi).
// Inputs count tokens in either order; zero heaps are valid. Errors: none;
// a pair outside uint64 is treated as a nonmatch.
func IsWythoffPPosition(a, b uint64) bool {
	x, y := min(a, b), max(a, b)
	lower, _, err := WythoffPair(y - x)
	return err == nil && lower == x
}

type wythoffMove struct {
	x, y uint64
	ok   bool
}

func (best *wythoffMove) consider(a, b, x, y uint64) {
	if x > a || y > b || (x == a && y == b) {
		return
	}
	if x != a && y != b && a-x != b-y {
		return
	}
	sum, carry := bits.Add64(x, y, 0)
	old, oldCarry := bits.Add64(best.x, best.y, 0)
	if !best.ok || carry > oldCarry || (carry == oldCarry && (sum > old || (sum == old && x > best.x))) {
		*best = wythoffMove{x, y, true}
	}
}

func (best *wythoffMove) pair(a, b, k uint64) {
	x, y, err := WythoffPair(k)
	if err == nil {
		best.consider(a, b, x, y)
		best.consider(a, b, y, x)
	}
}

// WythoffWinningMove returns remaining heaps in input order, keeping the most
// tokens, then the larger first heap. It considers pairs near v/phi and v/phi^2
// and the diagonal pair. Units: tokens. Errors: none; the flag is false exactly
// for P-positions, including (0,0).
func WythoffWinningMove(a, b uint64) (remainingA, remainingB uint64, found bool) {
	if IsWythoffPPosition(a, b) {
		return 0, 0, false
	}
	best := wythoffMove{}
	best.pair(a, b, max(a, b)-min(a, b))
	for _, v := range []uint64{a, b} {
		root := wythoffRoot(v)
		wide := new(big.Int).SetUint64(v)
		lower := new(big.Int).Sub(root, wide)
		lower.Rsh(lower, 1)
		upper := new(big.Int).Mul(wide, big.NewInt(3))
		upper.Sub(upper, root).Rsh(upper, 1)
		for _, estimate := range []*big.Int{lower, upper} {
			j := estimate.Uint64()
			start, end := uint64(0), uint64(math.MaxUint64)
			if j >= 3 {
				start = j - 3
			}
			if j <= math.MaxUint64-3 {
				end = j + 3
			}
			for k := start; ; k++ {
				best.pair(a, b, k)
				if k == end {
					break
				}
			}
		}
	}
	return best.x, best.y, best.ok
}
