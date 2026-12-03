package cgt

import (
	"errors"
	"math"
	"slices"
	"strings"
	"testing"
)

func TestBirthdayReplay(t *testing.T) {
	r := replay(t, "birthday", func(a []string) ([]string, error) { return one(Birthday(dyadic(a[0]))), nil })
	t.Logf("birthday: %+v", r)
	if r.Rows != 68 || r.ErrorRows != 0 {
		t.Fatal(r)
	}
}

func TestSimplestBetweenReplay(t *testing.T) {
	r := replay(t, "simplest_between", func(a []string) ([]string, error) {
		x, err := SimplestBetween(optDyadic(a[0]), optDyadic(a[1]))
		return one(x), err
	})
	t.Logf("simplest_between: %+v", r)
	if r.Rows != 88 || r.ErrorRows != 5 {
		t.Fatal(r)
	}
}

func TestSignExpansionReplay(t *testing.T) {
	r := replay(t, "sign_expansion", func(a []string) ([]string, error) {
		out := make([]int8, integer[int](a[1]))
		n, err := SignExpansion(dyadic(a[0]), out)
		if err != nil {
			return nil, err
		}
		var s strings.Builder
		for _, v := range out[:n] {
			if v > 0 {
				s.WriteByte('+')
			} else {
				s.WriteByte('-')
			}
		}
		text := s.String()
		if text == "" {
			text = "empty"
		}
		return []string{one(n)[0], text}, nil
	})
	t.Logf("sign_expansion: %+v", r)
	if r.Rows != 130 || r.ErrorRows != 65 {
		t.Fatal(r)
	}
}

func TestFromSignExpansionReplay(t *testing.T) {
	r := replay(t, "from_sign_expansion", func(a []string) ([]string, error) {
		text := "-"
		if len(a) != 0 {
			text = a[0]
		}
		x, err := FromSignExpansion(signs(text))
		return one(x), err
	})
	t.Logf("from_sign_expansion: %+v", r)
	if r.Rows != 72 || r.ErrorRows != 3 {
		t.Fatal(r)
	}
}

func TestCanonicalOptionsReplay(t *testing.T) {
	r := replay(t, "canonical_options", func(a []string) ([]string, error) {
		l, h := CanonicalOptions(dyadic(a[0]))
		return []string{showOpt(l), showOpt(h)}, nil
	})
	t.Logf("canonical_options: %+v", r)
	if r.Rows != 68 || r.ErrorRows != 0 {
		t.Fatal(r)
	}
}

func TestSignExpansionRoundTrip(t *testing.T) {
	for k := uint32(0); k < 6; k++ {
		for m := int64(-63); m < 64; m++ {
			x, err := NewDyadic(m, k)
			if err != nil {
				t.Fatal(err)
			}
			out := make([]int8, Birthday(x))
			n, err := SignExpansion(x, out)
			if err != nil || uint64(n) != Birthday(x) {
				t.Fatal(x, n, err)
			}
			back, err := FromSignExpansion(out[:n])
			if err != nil || back != x {
				t.Fatal(x, back, err)
			}
			neg, ok := x.CheckedNeg()
			if !ok || Birthday(neg) != Birthday(x) {
				t.Fatal(x)
			}
			negOut := make([]int8, len(out))
			nn, err := SignExpansion(neg, negOut)
			if err != nil || nn != n {
				t.Fatal(x, nn, err)
			}
			for i, s := range out {
				if s != -negOut[i] {
					t.Fatal(x, i)
				}
			}
		}
	}
}

func TestCanonicalOptionsSimplify(t *testing.T) {
	for k := uint32(1); k < 6; k++ {
		for m := int64(-63); m < 64; m++ {
			x, err := NewDyadic(m, k)
			if err != nil {
				t.Fatal(err)
			}
			if x.IsInteger() {
				continue
			}
			l, h := CanonicalOptions(x)
			if l == nil || h == nil || Birthday(*l) >= Birthday(x) || Birthday(*h) >= Birthday(x) {
				t.Fatal(x, l, h)
			}
			back, err := SimplestBetween(l, h)
			if err != nil || back != x {
				t.Fatal(x, back, err)
			}
		}
	}
}

func TestSimplestBetweenNamedValuesAndErrors(t *testing.T) {
	x, err := SimplestBetween(nil, nil)
	if err != nil || x != (Dyadic{}) {
		t.Fatal(x, err)
	}
	x, err = SimplestBetween(optDyadic("5/16"), optDyadic("1/2"))
	if err != nil || x != dyadic("3/8") {
		t.Fatal(x, err)
	}
	for _, lo := range []string{"1", "4"} {
		hi := "1"
		if lo == "4" {
			hi = "1/2"
		}
		_, err = SimplestBetween(optDyadic(lo), optDyadic(hi))
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "hi" {
			t.Fatal(err)
		}
	}
	_, err = FromSignExpansion([]int8{1, 0, -1})
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "signs" {
		t.Fatal(err)
	}
}

func TestSignExpansionBufferAndValidationOrder(t *testing.T) {
	out := []int8{7, 7, 7, 7}
	n, err := SignExpansion(dyadic("3/4"), out)
	if err != nil || n != 3 || !slices.Equal(out, []int8{1, -1, 1, 7}) {
		t.Fatal(out, n, err)
	}
	for _, x := range []Dyadic{dyadic("3/4"), DyadicFromInt(math.MinInt64)} {
		short := []int8{7, 7}
		_, err = SignExpansion(x, short)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "out" || !slices.Equal(short, []int8{7, 7}) {
			t.Fatal(short, err)
		}
	}
	path := make([]int8, 66)
	for i := range path {
		path[i] = -1
	}
	path[0] = 1
	if _, err = FromSignExpansion(path); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	path[len(path)-1] = 0
	_, err = FromSignExpansion(path)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "signs" {
		t.Fatal(err)
	}
}
