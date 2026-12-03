package cgt

import (
	"errors"
	"math"
	"testing"
)

func TestSubtractionGrundyReplay(t *testing.T) {
	r := replay(t, "subtraction_grundy", func(a []string) ([]string, error) {
		out := make([]uint32, integer[int](a[1]))
		err := SubtractionGrundy(list[uint32](a[0]), out)
		return one(showList(out)), err
	})
	t.Logf("subtraction_grundy: %+v", r)
	if r.Rows != 34 || r.ErrorRows != 5 {
		t.Fatal(r)
	}
}

func TestSubtractionPeriodReplay(t *testing.T) {
	r := replay(t, "subtraction_period", func(a []string) ([]string, error) {
		m, p, err := SubtractionPeriod(list[uint32](a[0]))
		return []string{one(m)[0], one(p)[0]}, err
	})
	t.Logf("subtraction_period: %+v", r)
	if r.Rows != 33 || r.ErrorRows != 5 {
		t.Fatal(r)
	}
}

func TestSubtractionGrundyConsecutiveMovesHaveModularValues(t *testing.T) {
	for k := uint32(1); k <= 6; k++ {
		set := make([]uint32, k)
		for i := range set {
			set[i] = uint32(i + 1)
		}
		checkSubtractionModular(t, set, 50)
	}
}

func checkSubtractionModular(t *testing.T, set []uint32, length int) {
	t.Helper()
	if len(set) > 64 {
		t.Fatal("set too large")
	}
	out := make([]uint32, length)
	if err := SubtractionGrundy(set, out); err != nil {
		t.Fatal(err)
	}
	for n, g := range out {
		if g != uint32(n)%(uint32(len(set))+1) {
			t.Fatal(set, n, g)
		}
	}
	m, p, err := SubtractionPeriod(set)
	if err != nil || m != 0 || p != len(set)+1 {
		t.Fatal(m, p, err)
	}
}

func TestSubtractionPeriodRepeatWithMinimalStartAndPeriod(t *testing.T) {
	for _, set := range [][]uint32{{1}, {2, 5}, {1, 3, 4}, {3, 17, 40, 63}, {64}, {1, 64}} {
		m, p, err := SubtractionPeriod(set)
		if err != nil || p <= 0 {
			t.Fatal(set, m, p, err)
		}
		out := make([]uint32, 3*(m+p)+64)
		if err = SubtractionGrundy(set, out); err != nil {
			t.Fatal(err)
		}
		for n, g := range out {
			if uint64(g) > uint64(len(set)) {
				t.Fatal(set, n, g)
			}
			if n >= m && n+p < len(out) && g != out[n+p] {
				t.Fatal(set, n)
			}
		}
		if m > 0 && out[m-1] == out[m-1+p] {
			t.Fatal("nonminimal start", set)
		}
		for shorter := 1; shorter < p; shorter++ {
			differs := false
			for n := m; n < m+p; n++ {
				differs = differs || out[n] != out[n+shorter]
			}
			if !differs {
				t.Fatal("nonminimal period", set, shorter)
			}
		}
	}
}

func TestSubtractionGrundyInvalidSetsBeforeOutputChanges(t *testing.T) {
	for _, set := range [][]uint32{nil, {0}, {2, 1}, {1, 1}, {65}} {
		out := make([]uint32, 8)
		for i := range out {
			out[i] = math.MaxUint32
		}
		for _, buf := range [][]uint32{out, nil} {
			var invalid *InvalidInputError
			if err := SubtractionGrundy(set, buf); !errors.As(err, &invalid) || invalid.Name != "set" {
				t.Fatal(set, err)
			}
		}
		for _, g := range out {
			if g != math.MaxUint32 {
				t.Fatal("output changed", set)
			}
		}
		_, _, err := SubtractionPeriod(set)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "set" {
			t.Fatal(set, err)
		}
	}
}

func TestSubtractionGrundyEmptyOutputAndLargestMoveSet(t *testing.T) {
	set := make([]uint32, 64)
	for i := range set {
		set[i] = uint32(i + 1)
	}
	if err := SubtractionGrundy(set, nil); err != nil {
		t.Fatal(err)
	}
	checkSubtractionModular(t, set, 200)
}
