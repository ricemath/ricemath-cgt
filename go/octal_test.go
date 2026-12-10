package cgt

import (
	"errors"
	"math"
	"slices"
	"testing"
)

func TestOctalGrundyReplay(t *testing.T) {
	r := replay(t, "octal_grundy", func(a []string) ([]string, error) {
		out := make([]uint32, integer[int](a[1]))
		e := OctalGrundy(a[0], out)
		return one(showList(out)), e
	})
	if r.Rows != 55 || r.ErrorRows != 6 {
		t.Fatal(r)
	}
}

func TestOctalPeriodReplay(t *testing.T) {
	r := replay(t, "octal_period", func(a []string) ([]string, error) {
		out := make([]uint32, integer[int](a[1]))
		n, p, ok, e := OctalPeriod(a[0], out)
		if !ok {
			return one("none"), e
		}
		return []string{one(n)[0], one(p)[0]}, e
	})
	if r.Rows != 31 || r.ErrorRows != 6 {
		t.Fatal(r)
	}
}

func TestHexGrundyReplay(t *testing.T) {
	r := replayFile(t, repoPath(t, "tests/data/hex_games.tsv"), "hex_grundy", func(a []string) ([]string, error) {
		out := make([]uint32, integer[int](a[1]))
		for i := range out {
			out[i] = 99
		}
		e := HexGrundy(a[0], out)
		if e != nil {
			for _, v := range out {
				if v != 99 {
					t.Fatal("invalid code mutated output")
				}
			}
		}
		return one(showList(out)), e
	})
	if r.Rows != 53 || r.ErrorRows != 8 || r.XRows != 30 {
		t.Fatal(r)
	}
}

func TestOctalPeriodKaylesCertificateAndMinimalStart(t *testing.T) {
	for _, length := range []int{100, 155, 156, 200} {
		out := make([]uint32, length)
		n, p, ok, e := OctalPeriod("0.77", out)
		if e != nil || ok != (length >= 156) {
			t.Fatal(length, n, p, ok, e)
		}
		if ok {
			if n != 71 || p != 12 || out[70] == out[82] {
				t.Fatal("nonminimal certificate")
			}
			for i := n; i < length-p; i++ {
				if out[i] != out[i+p] {
					t.Fatal(i)
				}
			}
		}
	}
}

func TestOctalGrundyParityAndSharedOutput(t *testing.T) {
	for _, code := range []string{"0.3", "0.7", "0.77", "0.07"} {
		g, p := make([]uint32, 100), make([]uint32, 100)
		if e := OctalGrundy(code, g); e != nil {
			t.Fatal(e)
		}
		n, period, ok, e := OctalPeriod(code, p)
		if e != nil || !slices.Equal(g, p) {
			t.Fatal(code, e)
		}
		if code == "0.3" || code == "0.7" {
			if !ok || n != 0 || period != 2 {
				t.Fatal(code, n, period)
			}
			for i, v := range g {
				if v != uint32(i%2) {
					t.Fatal(code, i, v)
				}
			}
		}
	}
}

func checkGameInvalid(t *testing.T, code string, f func(string, []uint32) error) {
	t.Helper()
	out := []uint32{math.MaxUint32, math.MaxUint32, math.MaxUint32}
	for _, buf := range [][]uint32{out, nil} {
		e := f(code, buf)
		var invalid *InvalidInputError
		if !errors.As(e, &invalid) || invalid.Name != "code" {
			t.Fatalf("%q: %v", code, e)
		}
	}
	for _, v := range out {
		if v != math.MaxUint32 {
			t.Fatal("invalid code wrote output")
		}
	}
}

func TestOctalGrundyInvalidCodesBeforeOutput(t *testing.T) {
	for _, code := range []string{"1.07", "0.8", "0.70", "0.", "0.111111111111111111111111111111111", "07", "", "0.0", "0.７", "0.7\n", " 0.7"} {
		checkGameInvalid(t, code, OctalGrundy)
		checkGameInvalid(t, code, func(c string, out []uint32) error { _, _, _, e := OctalPeriod(c, out); return e })
	}
}

func TestOctalGrundyEmptyOutputAndLongestCode(t *testing.T) {
	if e := OctalGrundy("0.7", nil); e != nil {
		t.Fatal(e)
	}
	for _, buf := range [][]uint32{nil, {99}} {
		_, _, ok, e := OctalPeriod("0.7", buf)
		if e != nil || ok {
			t.Fatal(ok, e)
		}
	}
	out := []uint32{99, 99}
	if e := OctalGrundy("0.00000000000000000000000000000001", out); e != nil || !slices.Equal(out, []uint32{0, 0}) {
		t.Fatal(out, e)
	}
	if _, _, ok, e := OctalPeriod("0.1", out); ok || e != nil {
		t.Fatal(ok, e)
	}
}

func TestHexGrundyOctalGamesAgree(t *testing.T) {
	for _, code := range []string{"0.77", "0.07", "0.1", "0.2", "0.4", "0.1234567"} {
		h, o := make([]uint32, 201), make([]uint32, 201)
		if e := HexGrundy(code, h); e != nil {
			t.Fatal(e)
		}
		if e := OctalGrundy(code, o); e != nil {
			t.Fatal(e)
		}
		if !slices.Equal(h, o) {
			t.Fatal(code)
		}
	}
}

func TestHexGrundySplittingAndPrefixes(t *testing.T) {
	split := make([]uint32, 3)
	if e := HexGrundy("4.0", split); e != nil || !slices.Equal(split, []uint32{0, 0, 1}) {
		t.Fatal(split, e)
	}
	for _, code := range []string{"4.0", "8.0", "c.0", "0.f", "4.77", "c.1"} {
		long := make([]uint32, 121)
		if e := HexGrundy(code, long); e != nil {
			t.Fatal(e)
		}
		for _, n := range []int{0, 1, 2, 3, 15, 60, 120} {
			short := make([]uint32, n)
			if e := HexGrundy(code, short); e != nil || !slices.Equal(short, long[:n]) {
				t.Fatal(code, n, e)
			}
		}
	}
}

func TestHexGrundyInvalidCodesPreserveOutput(t *testing.T) {
	for _, code := range []string{"", "0.", "4.", "0.0", "4.00", "0.F", "0.é", "c.10"} {
		checkGameInvalid(t, code, HexGrundy)
	}
}
