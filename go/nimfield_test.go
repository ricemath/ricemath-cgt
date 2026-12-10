package cgt

import (
	"errors"
	"math/big"
	"math/bits"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestNimOrderReplay(t *testing.T) {
	for _, tc := range []struct {
		name string
		f    func(uint64) (uint64, error)
	}{
		{"nim_sqrt", func(a uint64) (uint64, error) { return NimSqrt(a), nil }},
		{"nim_trace", func(a uint64) (uint64, error) { return NimTrace(a), nil }},
		{"nim_order", NimOrder},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replayUnary(t, tc.name, integer[uint64], tc.f)
			want := 0
			if tc.name == "nim_order" {
				want = 1
			}
			if r.Rows != 54 || r.ErrorRows != want {
				t.Fatalf("counts: %+v", r)
			}
		})
	}
}

func parseNim128(s string) Uint128 {
	v, ok := new(big.Int).SetString(s, 10)
	if !ok || v.Sign() < 0 || v.BitLen() > 128 {
		panic("bad uint128")
	}
	return Uint128{Hi: new(big.Int).Rsh(new(big.Int).Set(v), 64).Uint64(), Lo: v.Uint64()}
}

func showNim128(v Uint128) []string {
	n := new(big.Int).Lsh(new(big.Int).SetUint64(v.Hi), 64)
	return one(n.Or(n, new(big.Int).SetUint64(v.Lo)))
}

func nimDataReplay(t *testing.T, path, name string, f func([]string) ([]string, error)) Report {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	r := Report{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		cols := strings.Split(line, "\t")
		if len(cols) != 6 {
			t.Fatalf("bad fixture: %s", line)
		}
		if cols[0] != name {
			continue
		}
		r.Rows++
		got, err := f(fields(cols[2]))
		if cols[3] != "-" {
			r.ErrorRows++
			if !errorOK(cols[3], err) {
				t.Errorf("%s: %v", line, err)
			}
			continue
		}
		if failures := replayValues(&r, line, got, err, [2]string{cols[4], cols[5]}); len(failures) > 0 {
			t.Error(failures)
		}
	}
	t.Logf("%s %s: %+v", path, name, r)
	return r
}

func TestNimProduct128Replay(t *testing.T) {
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func([]string) ([]string, error)
	}{
		{"nim_product_128", 52, 0, func(a []string) ([]string, error) {
			return showNim128(NimProduct128(parseNim128(a[0]), parseNim128(a[1]))), nil
		}},
		{"nim_square_128", 22, 0, func(a []string) ([]string, error) { return showNim128(NimSquare128(parseNim128(a[0]))), nil }},
		{"nim_power_128", 30, 0, func(a []string) ([]string, error) {
			return showNim128(NimPower128(parseNim128(a[0]), parseNim128(a[1]))), nil
		}},
		{"nim_inverse_128", 24, 1, func(a []string) ([]string, error) { v, e := NimInverse128(parseNim128(a[0])); return showNim128(v), e }},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := nimDataReplay(t, repoPath(t, "tests/data/nim128.tsv"), tc.name, tc.f)
			if r.Rows != tc.rows || r.ErrorRows != tc.errors {
				t.Fatalf("counts: %+v", r)
			}
		})
	}
}

func TestNimDiscreteLogReplay(t *testing.T) {
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func([]string) ([]string, error)
	}{
		{"nim_discrete_log", 39, 7, func(a []string) ([]string, error) {
			v, e := NimDiscreteLog(integer[uint64](a[0]), integer[uint64](a[1]))
			return one(v), e
		}},
		{"nim_is_primitive", 10, 0, func(a []string) ([]string, error) { return one(NimIsPrimitive(integer[uint64](a[0]))), nil }},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := nimDataReplay(t, repoPath(t, "tests/data/nim_log.tsv"), tc.name, tc.f)
			if r.Rows != tc.rows || r.ErrorRows != tc.errors {
				t.Fatalf("counts: %+v", r)
			}
		})
	}
}

func TestNimOrderErrors(t *testing.T) {
	for _, tc := range []struct {
		name, reason string
		f            func() error
	}{
		{"a", "the nimber 0 has no multiplicative order", func() error { _, e := NimOrder(0); return e }},
		{"base", "the logarithm base must be nonzero", func() error { _, e := NimDiscreteLog(0, 0); return e }},
		{"a", "the logarithm target must be nonzero", func() error { _, e := NimDiscreteLog(1, 0); return e }},
		{"a", "the nimber 0 has no inverse", func() error { _, e := NimInverse128(Uint128{}); return e }},
	} {
		var invalid *InvalidInputError
		err := tc.f()
		if !errors.As(err, &invalid) || invalid.Name != tc.name || invalid.Reason != tc.reason {
			t.Fatalf("error: %v", err)
		}
	}
	if NimIsPrimitive(0) {
		t.Fatal("zero primitive")
	}
}

func TestNimSqrtLaws(t *testing.T) {
	v := append(nimValues(0x9E3779B97F4A7C15, 80), 0, 1, 1<<63, ^uint64(0))
	for i := 0; i+1 < len(v); i += 2 {
		a, b := v[i], v[i+1]
		if NimSquare(NimSqrt(a)) != a || NimSquare(NimSqrt(b)) != b || NimSqrt(NimProduct(a, b)) != NimProduct(NimSqrt(a), NimSqrt(b)) {
			t.Fatal("root laws")
		}
	}
}

func TestNimTraceLaws(t *testing.T) {
	v := nimValues(0xD1B54A32D192ED03, 80)
	for i := 0; i < len(v); i += 2 {
		a, b := v[i], v[i+1]
		if NimTrace(a^b) != NimTrace(a)^NimTrace(b) || NimTrace(NimSquare(a)) != NimTrace(a) || NimTrace(a) > 1 {
			t.Fatal("trace laws")
		}
	}
	for _, a := range []uint64{0, 1, 1 << 63, ^uint64(0)} {
		if NimTrace(a) > 1 || (a < 2 && NimTrace(a) != 0) {
			t.Fatal("trace edge")
		}
	}
}

func TestNimOrderLaws(t *testing.T) {
	v := append(nimValues(0x94D049BB133111EB, 40), 1<<63, ^uint64(0))
	for a := uint64(1); a < 256; a++ {
		v = append(v, a)
	}
	for _, a := range v {
		order, err := NimOrder(a)
		if err != nil || NimPower(a, order) != 1 || ^uint64(0)%order != 0 {
			t.Fatal("order laws")
		}
		for _, p := range nimPrimes {
			if order%p == 0 && NimPower(a, order/p) == 1 {
				t.Fatal("order minimality")
			}
		}
		if a < 256 && 255%order != 0 {
			t.Fatal("subfield order")
		}
	}
	for a, w := range map[uint64]uint64{1: 1, 2: 3} {
		v, e := NimOrder(a)
		if e != nil || v != w {
			t.Fatal("small order")
		}
	}
}

func TestNimDiscreteLogReducesExponents(t *testing.T) {
	state := uint64(0xD1B54A32D192ED03)
	for i := 0; i < 200; i++ {
		base := []uint64{1, 2, 3, 16, 255}[i%5]
		state = uint64(state*6364136223846793005) + 1
		order, err := NimOrder(base)
		if err != nil {
			t.Fatal(err)
		}
		v, err := NimDiscreteLog(base, NimPower(base, state))
		if err != nil || v != state%order {
			t.Fatalf("log: %v %d", err, v)
		}
	}
}

func TestNimDiscreteLogPrimitiveAdds(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/nim_log.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	var g uint64
	for _, line := range strings.Split(string(data), "\n") {
		f := strings.Split(line, "\t")
		if len(f) == 6 && f[0] == "nim_is_primitive" && f[4] == "true" {
			g = integer[uint64](f[2])
			break
		}
	}
	if g == 0 {
		t.Fatal("missing primitive")
	}
	x, y := ^uint64(0), uint64(1)<<63
	lx, e := NimDiscreteLog(g, x)
	if e != nil {
		t.Fatal(e)
	}
	ly, e := NimDiscreteLog(g, y)
	if e != nil {
		t.Fatal(e)
	}
	sum := new(big.Int).Add(new(big.Int).SetUint64(lx), new(big.Int).SetUint64(ly))
	sum.Mod(sum, new(big.Int).SetUint64(^uint64(0)))
	got, e := NimDiscreteLog(g, NimProduct(x, y))
	if e != nil || got != sum.Uint64() {
		t.Fatalf("log addition: %d %v", got, e)
	}
}

func TestNimInverse128Laws(t *testing.T) {
	one := Uint128{Lo: 1}
	full := Uint128{Hi: ^uint64(0), Lo: ^uint64(0)}
	if NimProduct128(Uint128{Hi: 1}, Uint128{Hi: 1}) != (Uint128{Hi: 1, Lo: 1 << 63}) || NimPower128(Uint128{}, Uint128{}) != one {
		t.Fatal("128 edges")
	}
	a := full
	for i := 0; i < 16; i++ {
		b := Uint128{Hi: a.Hi<<37 | a.Lo>>27, Lo: a.Lo<<37 | a.Hi>>27}
		inv, err := NimInverse128(a)
		if err != nil || NimProduct128(a, b) != NimProduct128(b, a) || NimSquare128(a) != NimProduct128(a, a) || NimPower128(a, full) != one || NimProduct128(a, inv) != one {
			t.Fatal("128 field laws")
		}
		if NimProduct128(Uint128{Lo: a.Lo}, Uint128{Lo: a.Lo ^ 7}) != (Uint128{Lo: NimProduct(a.Lo, a.Lo^7)}) {
			t.Fatal("128 embedding")
		}
		hi, lo := bits.Mul64(a.Lo, 6364136223846793005)
		lo, carry := bits.Add64(lo, 1, 0)
		a = Uint128{Hi: uint64(a.Hi*6364136223846793005) + hi + carry, Lo: lo}
	}
}
