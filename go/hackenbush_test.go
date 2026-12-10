package cgt

import (
	"errors"
	"slices"
	"testing"
)

func TestReplayBlueRedStringValue(t *testing.T) {
	r := replayUnary(t, "blue_red_string_value", colors, BlueRedStringValue)
	if r.Rows != 45 || r.ErrorRows != 2 {
		t.Fatalf("report: %+v", r)
	}
}

func TestReplayGreenTreeValue(t *testing.T) {
	r := replayUnary(t, "green_tree_value", list[uint32], GreenTreeValue)
	if r.Rows != 33 || r.ErrorRows != 3 {
		t.Fatalf("report: %+v", r)
	}
}

func TestReplayGreenGraphValue(t *testing.T) {
	r := replayFile(t, repoPath(t, "tests/data/green_graph.tsv"), "green_graph_value", func(a []string) ([]string, error) {
		v, err := GreenGraphValue(graphEdges(a[0]))
		return one(v), err
	})
	if r.Rows != 45 || r.ErrorRows != 2 || r.XRows != 42 {
		t.Fatalf("report: %+v", r)
	}
}

func TestBlueRedStringValueSingleColourIsPlusOrMinusN(t *testing.T) {
	for n := 0; n < 40; n++ {
		for _, blue := range []bool{false, true} {
			edges := make([]bool, n)
			for i := range edges {
				edges[i] = blue
			}
			want := int64(n)
			if !blue {
				want = -want
			}
			v, err := BlueRedStringValue(edges)
			if err != nil || v != DyadicFromInt(want) {
				t.Fatalf("n=%d blue=%v: %v, %v", n, blue, v, err)
			}
		}
	}
}

func TestBlueRedStringValueColourSwapNegatesTheValue(t *testing.T) {
	for k := uint32(0); k < 20; k++ {
		edges := make([]bool, k%12+1)
		swapped := make([]bool, len(edges))
		for i := range edges {
			bit := uint32(i) + k
			edges[i] = (bit*bit+bit/3)%2 == 1
			swapped[i] = !edges[i]
		}
		v, err := BlueRedStringValue(edges)
		if err != nil {
			t.Fatal(err)
		}
		neg, err := v.TryNeg()
		if err != nil {
			t.Fatal(err)
		}
		got, err := BlueRedStringValue(swapped)
		if err != nil || got != neg {
			t.Fatalf("seed %d: %v, %v", k, got, err)
		}
	}
}

func TestBlueRedStringValueShortStringsMatchBerlekamp(t *testing.T) {
	for _, tc := range []struct {
		edges []bool
		want  string
	}{
		{[]bool{true, false}, "1/2"},
		{[]bool{true, false, false}, "1/4"},
		{[]bool{true, true, false}, "3/2"},
	} {
		v, err := BlueRedStringValue(tc.edges)
		wantDyadic(t, v, err, tc.want)
	}
}

func TestBlueRedStringValueExponentAbove62IsNoValue(t *testing.T) {
	edges := make([]bool, 64)
	edges[0] = true
	if _, err := BlueRedStringValue(edges); !errors.Is(err, ErrNoValue) {
		t.Fatalf("expected NoValue: %v", err)
	}
	v, err := BlueRedStringValue(edges[:63])
	wantDyadic(t, v, err, tiny)
}

func stalk(n uint32) []uint32 {
	parent := make([]uint32, n)
	for i := range parent {
		parent[i] = uint32(i)
	}
	return parent
}

func twoStalks(a, b uint32) []uint32 {
	parent := stalk(a)
	if b > 0 {
		parent = append(parent, 0)
		for k := uint32(1); k < b; k++ {
			parent = append(parent, a+k)
		}
	}
	return parent
}

func TestGreenTreeValueGreenStalkIsItsLength(t *testing.T) {
	for n := uint32(0); n <= 256; n++ {
		v, err := GreenTreeValue(stalk(n))
		if err != nil || v != uint64(n) {
			t.Fatalf("stalk %d: %d, %v", n, v, err)
		}
	}
}

func TestGreenTreeValueGreenGroundEdgesAreParity(t *testing.T) {
	for n := 0; n <= 256; n++ {
		v, err := GreenTreeValue(make([]uint32, n))
		if err != nil || v != uint64(n%2) {
			t.Fatalf("star %d: %d, %v", n, v, err)
		}
	}
}

func TestGreenTreeValueGreenTwoStalksAreNimSum(t *testing.T) {
	check := func(a, b uint32) {
		t.Helper()
		v, err := GreenTreeValue(twoStalks(a, b))
		if err != nil || v != uint64(a)^uint64(b) {
			t.Fatalf("a=%d b=%d: %d, %v", a, b, v, err)
		}
	}
	for a := uint32(0); a < 24; a++ {
		for b := uint32(0); b < 24; b++ {
			check(a, b)
		}
	}
	for _, pair := range [][2]uint32{{0, 256}, {256, 0}, {128, 128}, {1, 255}, {255, 1}, {7, 249}} {
		check(pair[0], pair[1])
	}
}

func TestGreenTreeValueGreenBadParentIsInvalidInput(t *testing.T) {
	for _, parent := range [][]uint32{{1}, {0, 2}, {0, 1, 3}, {0, 3, 1}, {5}, make([]uint32, 257)} {
		_, err := GreenTreeValue(parent)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "parent" {
			t.Fatalf("%v: %v", parent, err)
		}
	}
	bad := make([]uint32, 257)
	bad[0] = 1
	_, err := GreenTreeValue(bad)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Reason != "a green Hackenbush tree has at most 256 edges" {
		t.Fatalf("validation order: %v", err)
	}
}

func TestGreenGraphValueTrees(t *testing.T) {
	for n := 0; n <= 256; n++ {
		parents := make([]uint32, n)
		edges := make([][2]uint32, n)
		for i := range parents {
			parents[i] = uint32(i) / 2
			edges[i] = [2]uint32{parents[i], uint32(i + 1)}
		}
		v, err := GreenGraphValue(edges)
		want, treeErr := GreenTreeValue(parents)
		if err != nil || treeErr != nil || v != want {
			t.Fatalf("tree %d: %d != %d: %v %v", n, v, want, err, treeErr)
		}
	}
}

func TestGreenGraphValueTreesAndGraphSymmetries(t *testing.T) {
	cycle := func(n uint32) [][2]uint32 {
		e := make([][2]uint32, n)
		for i := range e {
			e[i] = [2]uint32{uint32(i), (uint32(i) + 1) % n}
		}
		return e
	}
	for n := uint32(1); n <= 6; n++ {
		for m := uint32(1); m <= 6; m++ {
			joined := cycle(n)
			other := cycle(m)
			v, err := GreenGraphValue(joined)
			if err != nil {
				t.Fatal(err)
			}
			w, err := GreenGraphValue(other)
			if err != nil {
				t.Fatal(err)
			}
			for _, e := range other {
				for i := range e {
					if e[i] != 0 {
						e[i] += n
					}
				}
				joined = append(joined, e)
			}
			checkGraph(t, joined, v^w)
			joined = append(joined, [2]uint32{250, 251}, [2]uint32{251, 252}, [2]uint32{252, 250}, [2]uint32{253, 253})
			checkGraph(t, joined, v^w)
			slices.Reverse(joined)
			rename := func(x uint32) uint32 {
				if x == 0 {
					return 0
				}
				return 257 - x
			}
			renamed := make([][2]uint32, len(joined))
			for i, e := range joined {
				renamed[i] = [2]uint32{rename(e[1]), rename(e[0])}
			}
			checkGraph(t, renamed, v^w)
			checkGraph(t, joined, v^w)
		}
	}
}

func checkGraph(t *testing.T, edges [][2]uint32, want uint64) {
	t.Helper()
	v, err := GreenGraphValue(edges)
	if err != nil || v != want {
		t.Fatalf("graph %v: %d != %d: %v", edges, v, want, err)
	}
}
