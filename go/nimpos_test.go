package cgt

import (
	"errors"
	"math"
	"math/big"
	"testing"

	"github.com/ricemath/ricemath-cgt-rust/go/internal/fixture"
)

func showNimMove(i int, v uint64, ok bool) []string {
	if !ok {
		return one("none")
	}
	return []string{one(i)[0], one(v)[0]}
}

func TestNimWinningMoveReplay(t *testing.T) {
	for _, tc := range []struct {
		name       string
		rows, errs int
		f          func([]string) ([]string, error)
	}{
		{"nim_winning_move", 41, 0, func(a []string) ([]string, error) { return showNimMove(NimWinningMove(list[uint64](a[0]))), nil }},
		{"misere_nim_is_p_position", 41, 0, func(a []string) ([]string, error) { return one(MisereNimIsPPosition(list[uint64](a[0]))), nil }},
		{"moore_nim_is_p_position", 134, 11, func(a []string) ([]string, error) {
			v, e := MooreNimIsPPosition(list[uint64](a[0]), integer[uint32](a[1]))
			return one(v), e
		}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay(t, tc.name, tc.f)
			if r.Rows != tc.rows || r.ErrorRows != tc.errs {
				t.Fatalf("counts: %+v", r)
			}
		})
	}
}

func nimVariantRows(t *testing.T, name string, f func([]string) []string) Report {
	t.Helper()
	table, err := fixture.Read("../tests/data/nim_variants.tsv")
	if err != nil {
		t.Fatal(err)
	}
	r := Report{}
	for _, row := range table.Rows {
		if row[0] != name {
			continue
		}
		r.Rows++
		got := f(fields(row[2]))
		x := row[5]
		if x == "P" || x == "N" {
			p := got[0] == "none"
			if name == "lasker_nim_is_p_position" {
				p = got[0] == "true"
			}
			if p != (x == "P") {
				t.Errorf("route X: %v", row)
			}
			r.XRows++
			x = "-"
		}
		if failures := replayValues(&r, row[1], got, nil, [2]string{row[4], x}); len(failures) > 0 {
			t.Error(failures)
		}
	}
	t.Logf("%s: %+v", name, r)
	return r
}

func TestStaircaseNimWinningMoveReplay(t *testing.T) {
	r := nimVariantRows(t, "staircase_nim_winning_move", func(a []string) []string {
		coins := list[uint64](a[0])
		i, c, ok := StaircaseNimWinningMove(coins)
		if ok {
			if c == 0 || c > coins[i] {
				t.Fatalf("illegal move: %v %d %d", coins, i, c)
			}
			before := coinTotal(coins)
			coins[i] -= c
			if i > 0 {
				coins[i-1] += c
			} else {
				before.Sub(before, new(big.Int).SetUint64(c))
			}
			if before.Cmp(coinTotal(coins)) != 0 {
				t.Fatal("coin conservation")
			}
			if _, _, next := StaircaseNimWinningMove(coins); next {
				t.Fatal("move must reach P position")
			}
		}
		return showNimMove(i, c, ok)
	})
	if r.Rows != 27 {
		t.Fatal(r)
	}
}

func coinTotal(v []uint64) *big.Int {
	n := new(big.Int)
	for _, c := range v {
		n.Add(n, new(big.Int).SetUint64(c))
	}
	return n
}

func TestLaskerNimGrundyReplay(t *testing.T) {
	r := nimVariantRows(t, "lasker_nim_grundy", func(a []string) []string { return one(LaskerNimGrundy(integer[uint64](a[0]))) })
	if r.Rows != 47 {
		t.Fatal(r)
	}
}

func TestLaskerNimIsPPositionReplay(t *testing.T) {
	r := nimVariantRows(t, "lasker_nim_is_p_position", func(a []string) []string {
		h := list[uint64](a[0])
		s := uint64(0)
		small := true
		for _, v := range h {
			s ^= LaskerNimGrundy(v)
			small = small && v < math.MaxUint64
		}
		p := LaskerNimIsPPosition(h)
		if small && p != (s == 0) {
			t.Fatal("Grundy xor")
		}
		return one(p)
	})
	if r.Rows != 21 {
		t.Fatal(r)
	}
}

func nimPositions() [][]uint64 {
	x := uint64(0x9E3779B97F4A7C15)
	next := func() uint64 { x ^= x << 13; x ^= x >> 7; x ^= x << 17; return x }
	positions := make([][]uint64, 30)
	for i := range positions {
		top := uint64(16)
		if i%3 == 0 {
			top = math.MaxUint64
		}
		h := make([]uint64, 1+next()%5)
		for j := range h {
			h[j] = next() % top
		}
		positions[i] = h
	}
	return positions
}

func TestNimWinningMoveProperties(t *testing.T) {
	for _, h := range nimPositions() {
		s := nimSum(h)
		i, v, ok := NimWinningMove(h)
		if ok {
			if s == 0 || v >= h[i] {
				t.Fatal("illegal winning move")
			}
			after := append([]uint64(nil), h...)
			after[i] = v
			if nimSum(after) != 0 {
				t.Fatal("nonzero result")
			}
			for j := 0; j < i; j++ {
				if h[j]^s < h[j] {
					t.Fatal("not first move")
				}
			}
		} else if s != 0 {
			t.Fatal("missing move")
		}
		h = append(h, s)
		if _, _, ok := NimWinningMove(h); ok {
			t.Fatal("balanced position")
		}
	}
	if _, _, ok := NimWinningMove(nil); ok {
		t.Fatal("empty position")
	}
}

func TestMooreNimIsPPositionProperties(t *testing.T) {
	for _, h := range nimPositions() {
		for range 2 {
			v, e := MooreNimIsPPosition(h, 1)
			if e != nil || v != (nimSum(h) == 0) {
				t.Fatal("Nim_1 differs", e)
			}
			h = append(h, nimSum(h))
		}
	}
	for _, h := range [][]uint64{nil, {1, 2, 3}} {
		_, e := MooreNimIsPPosition(h, 0)
		var invalid *InvalidInputError
		if !errors.As(e, &invalid) || invalid.Name != "k" {
			t.Fatal(e)
		}
	}
	for _, tc := range []struct {
		h    []uint64
		k    uint32
		want bool
	}{{nil, 1, true}, {nil, math.MaxUint32, true}, {[]uint64{math.MaxUint64}, math.MaxUint32, false}, {[]uint64{math.MaxUint64, math.MaxUint64, math.MaxUint64}, 2, true}} {
		v, e := MooreNimIsPPosition(tc.h, tc.k)
		if e != nil || v != tc.want {
			t.Fatal(tc, e)
		}
	}
}

func TestMisereNimIsPPositionProperties(t *testing.T) {
	for _, h := range nimPositions() {
		h = append(h, 2)
		if MisereNimIsPPosition(h) != (nimSum(h) == 0) {
			t.Fatal(h)
		}
		h = append(h, nimSum(h))
		if !MisereNimIsPPosition(h) {
			t.Fatal(h)
		}
	}
	for _, tc := range []struct {
		h    []uint64
		want bool
	}{{nil, false}, {[]uint64{1, 1, 1}, true}, {[]uint64{1, 1}, false}} {
		if MisereNimIsPPosition(tc.h) != tc.want {
			t.Fatal(tc)
		}
	}
}

func TestLaskerNimGrundyEdges(t *testing.T) {
	if !LaskerNimIsPPosition(nil) || !LaskerNimIsPPosition([]uint64{math.MaxUint64, math.MaxUint64}) || LaskerNimIsPPosition([]uint64{math.MaxUint64}) {
		t.Fatal("wide Grundy xor")
	}
	if LaskerNimGrundy(0) != 0 || LaskerNimGrundy(math.MaxUint64) != math.MaxUint64 {
		t.Fatal("Grundy boundary")
	}
	if _, _, ok := StaircaseNimWinningMove(nil); ok {
		t.Fatal("empty staircase")
	}
}
