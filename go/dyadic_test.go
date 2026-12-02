package cgt

import (
	"errors"
	"math"
	"regexp"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cgt-rust/go/internal/fixture"
)

func dy(t *testing.T, s string) Dyadic {
	t.Helper()
	d, err := ParseDyadic(s)
	if err != nil {
		t.Fatalf("ParseDyadic(%q): %v", s, err)
	}
	return d
}

func wantDyadic(t *testing.T, got Dyadic, err error, want string) {
	t.Helper()
	if err != nil || got != dy(t, want) {
		t.Fatalf("got %v, %v; want %s", got, err, want)
	}
}

func wantChecked(t *testing.T, got Dyadic, ok bool, want string) {
	t.Helper()
	if !ok || got != dy(t, want) {
		t.Fatalf("got %v, %v; want %s", got, ok, want)
	}
}

const tiny = "1/4611686018427387904"

func TestDyadicLowestTermsAndText(t *testing.T) {
	got, err := NewDyadic(12, 3)
	wantDyadic(t, got, err, "3/2")
	got, err = NewDyadic(0, 9)
	wantDyadic(t, got, err, "0")
	got, err = NewDyadic(2, 63)
	wantDyadic(t, got, err, tiny)
	if dy(t, "-8/4") != DyadicFromInt(-2) || !dy(t, "-8/4").IsInteger() || dy(t, "1/2").IsInteger() {
		t.Fatal("integer reduction")
	}
	var invalid *InvalidInputError
	if _, err = NewDyadic(1, 63); !errors.As(err, &invalid) || invalid.Name != "exp" {
		t.Fatalf("NewDyadic(1, 63): %v", err)
	}
	for _, bad := range []string{"", "1/3", "x", "1/0", "1/", "/2", "99999999999999999999"} {
		if _, err = ParseDyadic(bad); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%q: %v", bad, err)
		}
	}
	if dy(t, tiny).Exponent() != 62 || dy(t, "-5/8").Floor() != -1 || dy(t, "7/2").Floor() != 3 {
		t.Fatal("exponent or floor")
	}
	if dy(t, "-9223372036854775808").Numerator() != math.MinInt64 {
		t.Fatal("numerator")
	}
}

func TestDyadicReductionLimits(t *testing.T) {
	got, err := NewDyadic(0, math.MaxUint32)
	wantDyadic(t, got, err, "0")
	got, err = NewDyadic(math.MinInt64, 63)
	wantDyadic(t, got, err, "-1")
	got, err = ParseDyadic("-9223372036854775808/9223372036854775808")
	wantDyadic(t, got, err, "-1")
	if _, err = ParseDyadic("1/9223372036854775808"); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("unreducible exponent 63: %v", err)
	}
}

func TestDyadicArithmeticIsExactOrNone(t *testing.T) {
	r, ok := dy(t, "3/4").CheckedAdd(dy(t, "1/4"))
	wantChecked(t, r, ok, "1")
	r, ok = dy(t, "3/4").CheckedSub(dy(t, "7/8"))
	wantChecked(t, r, ok, "-1/8")
	r, ok = dy(t, "5/2").CheckedNeg()
	wantChecked(t, r, ok, "-5/2")
	r, ok = dy(t, "5/2").CheckedHalf()
	wantChecked(t, r, ok, "5/4")
	r, ok = dy(t, "6").CheckedHalf()
	wantChecked(t, r, ok, "3")
	r, ok = dy(t, "9223372036854775807/4").CheckedAdd(dy(t, "1/4"))
	wantChecked(t, r, ok, "2305843009213693952")
	if _, ok = dy(t, tiny).CheckedHalf(); ok {
		t.Error("half at exponent 62")
	}
	if _, ok = DyadicFromInt(math.MaxInt64).CheckedAdd(DyadicFromInt(1)); ok {
		t.Error("add overflow")
	}
	if _, ok = DyadicFromInt(math.MinInt64).CheckedNeg(); ok {
		t.Error("neg overflow")
	}
	half := dy(t, "1/2")
	s, err := half.TryAdd(half)
	wantDyadic(t, s, err, "1")
	s, err = half.TrySub(half)
	wantDyadic(t, s, err, "0")
	s, err = half.TryNeg()
	wantDyadic(t, s, err, "-1/2")
	s, err = half.TryHalf()
	wantDyadic(t, s, err, "1/4")
	if _, err = DyadicFromInt(math.MinInt64).TryNeg(); !errors.Is(err, ErrNoValue) {
		t.Fatalf("TryNeg: %v", err)
	}
	if _, err = dy(t, tiny).TryHalf(); !errors.Is(err, ErrNoValue) {
		t.Fatalf("TryHalf: %v", err)
	}
}

func TestDyadicOrder(t *testing.T) {
	names := []string{"1/2", "-3", "5/8", "0", "-" + tiny}
	v := make([]Dyadic, len(names))
	for i, n := range names {
		v[i] = dy(t, n)
	}
	slices.SortFunc(v, Dyadic.Cmp)
	for i, n := range []string{"-3", "-" + tiny, "0", "1/2", "5/8"} {
		if v[i] != dy(t, n) {
			t.Fatalf("position %d: %v", i, v[i])
		}
	}
	if DyadicFromInt(math.MaxInt64).Cmp(dy(t, "9223372036854775807/2")) != 1 || dy(t, "6/8").Cmp(dy(t, "3/4")) != 0 {
		t.Fatal("Cmp")
	}
}

func TestDyadicDisplay(t *testing.T) {
	for in, want := range map[string]string{"-12/8": "-3/2", "0": "0", tiny: tiny} {
		if got := dy(t, in).String(); got != want {
			t.Errorf("%q: %q", in, got)
		}
	}
}

var dyadicText = regexp.MustCompile(`^-?[0-9]+(/[0-9]+)?$`)

// TestDyadicFixtureReplay reads every dyadic argument and output of the
// fixture functions that carry dyadics, as the Rust tests of the exact type do.
func TestDyadicFixtureReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	if err != nil {
		t.Fatal(err)
	}
	fn, args, out, errCol := table.Col("function"), table.Col("args"), table.Col("o"), table.Col("error")
	checked, mismatches := 0, 0
	for _, row := range table.Rows {
		switch row[fn] {
		case "simplest_between", "thermograph_of_number", "blue_red_string_value":
		default:
			continue
		}
		fields := strings.Split(row[args], ";")
		if row[fn] != "thermograph_of_number" || row[errCol] == "-" {
			fields = append(fields, row[out])
		}
		for _, f := range fields {
			if !dyadicText.MatchString(f) {
				continue
			}
			d, perr := ParseDyadic(f)
			if perr != nil {
				continue
			}
			checked++
			if again, rerr := ParseDyadic(d.String()); rerr != nil || again != d {
				mismatches++
				t.Errorf("round trip of %q", f)
			}
		}
	}
	t.Logf("dyadic replay: %d fields checked, %d mismatches", checked, mismatches)
	if checked == 0 {
		t.Fatal("no dyadic field found")
	}
}
