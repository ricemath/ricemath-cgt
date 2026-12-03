package cgt

func nimProduct(a, b uint64, width uint) uint64 {
	if width == 1 {
		return a & b
	}
	h := width / 2
	mask := (uint64(1) << h) - 1
	a0, a1, b0, b1 := a&mask, a>>h, b&mask, b>>h
	lo := nimProduct(a0, b0, h)
	hi := nimProduct(a1, b1, h)
	mid := nimProduct(a0^a1, b0^b1, h)
	return ((mid ^ lo) << h) ^ lo ^ nimProduct(hi, uint64(1)<<(h-1), h)
}

// NimProduct returns a (x) b in the field of nimbers below 2^64.
// Inputs and output are dimensionless, with multiplicative unit 1; no errors.
func NimProduct(a, b uint64) uint64 { return nimProduct(a, b, 64) }

// NimSquare returns the nim square a (x) a for any uint64 nimber.
// Inputs and output are dimensionless; no errors.
func NimSquare(a uint64) uint64 { return nimProduct(a, a, 64) }

// NimPower returns the nim power a^e, with a^0 = 1 even when a = 0.
// The nimber and exponent are dimensionless; no errors.
func NimPower(a, e uint64) uint64 {
	base, value := a, uint64(1)
	for e > 0 {
		if e&1 != 0 {
			value = nimProduct(value, base, 64)
		}
		base = nimProduct(base, base, 64)
		e >>= 1
	}
	return value
}

// NimInverse returns the nim inverse 1/a = a^(2^64 - 2).
// Values are dimensionless. Zero returns InvalidInputError with Name "a".
func NimInverse(a uint64) (uint64, error) {
	if a == 0 {
		return 0, &InvalidInputError{Name: "a", Reason: "the nimber 0 has no inverse"}
	}
	return NimPower(a, ^uint64(0)-1), nil
}
