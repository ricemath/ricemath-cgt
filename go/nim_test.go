package cgt

import (
	"errors"
	"testing"
)

func nimValues(seed uint64, n int) []uint64 {
	v := make([]uint64, n)
	for i := range v {
		seed ^= seed << 13
		seed ^= seed >> 7
		seed ^= seed << 17
		v[i] = seed
	}
	return v
}

func TestNimProductReplay(t *testing.T) {
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func([]string) ([]string, error)
	}{
		{"nim_product", 248, 0, func(a []string) ([]string, error) {
			return one(NimProduct(integer[uint64](a[0]), integer[uint64](a[1]))), nil
		}},
		{"nim_square", 49, 0, func(a []string) ([]string, error) { return one(NimSquare(integer[uint64](a[0]))), nil }},
		{"nim_power", 90, 0, func(a []string) ([]string, error) {
			return one(NimPower(integer[uint64](a[0]), integer[uint64](a[1]))), nil
		}},
		{"nim_inverse", 49, 1, func(a []string) ([]string, error) { v, e := NimInverse(integer[uint64](a[0])); return one(v), e }},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay(t, tc.name, tc.f)
			if r.Rows != tc.rows || r.ErrorRows != tc.errors {
				t.Fatalf("counts: %+v", r)
			}
		})
	}
}

func TestNimInverseErrors(t *testing.T) {
	_, err := NimInverse(0)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "a" || invalid.Reason != "the nimber 0 has no inverse" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("error: %v", err)
	}
}

func TestNimProductFieldLaws(t *testing.T) {
	v := nimValues(0x9E3779B97F4A7C15, 60)
	for i := 0; i+2 < len(v); i++ {
		a, b, c := v[i], v[i+1], v[i+2]
		inv, err := NimInverse(a)
		if err != nil || NimProduct(a, b) != NimProduct(b, a) || NimProduct(NimProduct(a, b), c) != NimProduct(a, NimProduct(b, c)) || NimProduct(a, b^c) != NimProduct(a, b)^NimProduct(a, c) || NimProduct(a, 1) != a || NimSquare(a^b) != NimSquare(a)^NimSquare(b) || NimProduct(a, inv) != 1 || NimPower(a, ^uint64(0)) != 1 {
			t.Fatalf("field laws: %x", a)
		}
	}
}

func TestNimProductSubfieldsAndFermatPowers(t *testing.T) {
	for k := uint(0); k < 6; k++ {
		f := uint64(1) << (1 << k)
		v := nimValues(uint64(k)+7, 40)
		for i := 0; i+1 < len(v); i++ {
			if NimProduct(v[i]%f, v[i+1]%f) >= f {
				t.Fatal("subfield")
			}
		}
		if NimSquare(f) != f^(f>>1) {
			t.Fatal("Fermat square")
		}
		for j := k + 1; j < 6; j++ {
			g := uint64(1) << (1 << j)
			if NimProduct(f, g) != f*g {
				t.Fatal("Fermat product")
			}
		}
	}
}

func TestNimPowerLaws(t *testing.T) {
	v := nimValues(12345, 20)
	for i := 0; i+2 < len(v); i++ {
		a, m, n := v[i], v[i+1]%1000003, v[i+2]%1000003
		if NimPower(a, m+n) != NimProduct(NimPower(a, m), NimPower(a, n)) || NimPower(a, m*n) != NimPower(NimPower(a, m), n) {
			t.Fatal("power laws")
		}
	}
	if NimPower(0, 5) != 0 || NimPower(0, 0) != 1 {
		t.Fatal("zero powers")
	}
}

func TestNimProductSmallField(t *testing.T) {
	for _, tc := range []struct{ a, b, w uint64 }{{2, 3, 1}, {3, 3, 2}, {1, ^uint64(0), ^uint64(0)}, {0, ^uint64(0), 0}} {
		if NimProduct(tc.a, tc.b) != tc.w {
			t.Fatal(tc)
		}
	}
	inv, err := NimInverse(1)
	if NimSquare(3) != 2 || NimPower(3, 3) != 1 || inv != 1 || err != nil {
		t.Fatal("small field")
	}
}
