//go:build cgo

package cgtcgo

import (
	"errors"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"

	cgt "github.com/ricemath/ricemath-cgt-rust/go"
	"github.com/ricemath/ricemath-cgt-rust/go/internal/fixture"
)

const fixturePath = "../../tests/fixtures/exact.tsv"

// Short copies of the argument parsers of go/replay_test.go, which a test
// package cannot import. A fixture field that does not parse is a bug: panic.

func fields(s string) []string {
	if s == "-" {
		return nil
	}
	return strings.Split(s, ";")
}

func u64(s string) uint64 {
	v, err := strconv.ParseUint(s, 10, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func list[T uint32 | uint64](s string) []T {
	if s == "empty" {
		return nil
	}
	var v []T
	for _, p := range strings.Split(s, ",") {
		v = append(v, T(u64(p)))
	}
	return v
}

func dy(s string) cgt.Dyadic {
	v, err := cgt.ParseDyadic(s)
	if err != nil {
		panic(err)
	}
	return v
}

func optDy(s string) *cgt.Dyadic {
	if s == "none" {
		return nil
	}
	v := dy(s)
	return &v
}

func showOpt(v *cgt.Dyadic) string {
	if v == nil {
		return "none"
	}
	return v.String()
}

func showList[T any](v []T) string {
	if len(v) == 0 {
		return "empty"
	}
	s := make([]string, len(v))
	for i, x := range v {
		s[i] = fmt.Sprint(x)
	}
	return strings.Join(s, ",")
}

func one(v any) []string {
	return []string{fmt.Sprint(v)}
}

func signs(s string) []int8 {
	if s == "empty" {
		return nil
	}
	var v []int8
	for _, c := range s {
		x := int8(0)
		switch c {
		case '+':
			x = 1
		case '-':
			x = -1
		}
		v = append(v, x)
	}
	return v
}

func colors(s string) []bool {
	if s == "empty" {
		return nil
	}
	var v []bool
	for _, c := range s {
		v = append(v, c == 'B')
	}
	return v
}

// sel picks the cgo function when c is true, else the pure Go function.
func sel[F any](c bool, pure, viaC F) F {
	if c {
		return viaC
	}
	return pure
}

// errKind gives the error type and the input name, to compare two packages.
func errKind(err error) string {
	var invalid *cgt.InvalidInputError
	switch {
	case err == nil:
		return "none"
	case errors.As(err, &invalid):
		return "invalid:" + invalid.Name
	case errors.Is(err, cgt.ErrNoValue):
		return "novalue"
	}
	return "other:" + err.Error()
}

type thermo interface {
	Mast() cgt.Dyadic
	Temperature() cgt.Dyadic
	LeftWall() [][2]cgt.Dyadic
	RightWall() [][2]cgt.Dyadic
}

func thermoFields(g thermo) []string {
	out := make([]string, 0, 4)
	out = append(out, g.Mast().String(), g.Temperature().String())
	for _, wall := range [][][2]cgt.Dyadic{g.LeftWall(), g.RightWall()} {
		parts := make([]string, 0, len(wall))
		for _, p := range wall {
			parts = append(parts, p[0].String()+":"+p[1].String())
		}
		out = append(out, strings.Join(parts, ","))
	}
	return out
}

// cases maps a Rust function name to one body that runs the pure Go function
// (c false) or the cgo function (c true) on the fields of a fixture row.
var cases = map[string]func(a []string, c bool) ([]string, error){
	"nim_product": func(a []string, c bool) ([]string, error) {
		return one(sel(c, cgt.NimProduct, NimProduct)(u64(a[0]), u64(a[1]))), nil
	},
	"nim_square": func(a []string, c bool) ([]string, error) {
		return one(sel(c, cgt.NimSquare, NimSquare)(u64(a[0]))), nil
	},
	"nim_power": func(a []string, c bool) ([]string, error) {
		return one(sel(c, cgt.NimPower, NimPower)(u64(a[0]), u64(a[1]))), nil
	},
	"nim_inverse": func(a []string, c bool) ([]string, error) {
		v, err := sel(c, cgt.NimInverse, NimInverse)(u64(a[0]))
		return one(v), err
	},
	"nim_sqrt": func(a []string, c bool) ([]string, error) {
		return one(sel(c, cgt.NimSqrt, NimSqrt)(u64(a[0]))), nil
	},
	"nim_trace": func(a []string, c bool) ([]string, error) {
		return one(sel(c, cgt.NimTrace, NimTrace)(u64(a[0]))), nil
	},
	"nim_order": func(a []string, c bool) ([]string, error) {
		v, err := sel(c, cgt.NimOrder, NimOrder)(u64(a[0]))
		return one(v), err
	},
	"wythoff_pair": func(a []string, c bool) ([]string, error) {
		l, h, err := sel(c, cgt.WythoffPair, WythoffPair)(u64(a[0]))
		return []string{fmt.Sprint(l), fmt.Sprint(h)}, err
	},
	"is_wythoff_p_position": func(a []string, c bool) ([]string, error) {
		return one(sel(c, cgt.IsWythoffPPosition, IsWythoffPPosition)(u64(a[0]), u64(a[1]))), nil
	},
	"wythoff_winning_move": func(a []string, c bool) ([]string, error) {
		l, h, ok := sel(c, cgt.WythoffWinningMove, WythoffWinningMove)(u64(a[0]), u64(a[1]))
		if !ok {
			return one("none"), nil
		}
		return []string{fmt.Sprint(l), fmt.Sprint(h)}, nil
	},
	"birthday": func(a []string, c bool) ([]string, error) {
		return one(sel(c, cgt.Birthday, Birthday)(dy(a[0]))), nil
	},
	"nim_winning_move": func(a []string, c bool) ([]string, error) {
		i, n, ok := sel(c, cgt.NimWinningMove, NimWinningMove)(list[uint64](a[0]))
		if !ok {
			return one("none"), nil
		}
		return []string{fmt.Sprint(i), fmt.Sprint(n)}, nil
	},
	"misere_nim_is_p_position": func(a []string, c bool) ([]string, error) {
		return one(sel(c, cgt.MisereNimIsPPosition, MisereNimIsPPosition)(list[uint64](a[0]))), nil
	},
	"moore_nim_is_p_position": func(a []string, c bool) ([]string, error) {
		v, err := sel(c, cgt.MooreNimIsPPosition, MooreNimIsPPosition)(list[uint64](a[0]), uint32(u64(a[1])))
		return one(v), err
	},
	"subtraction_grundy": func(a []string, c bool) ([]string, error) {
		out := make([]uint32, u64(a[1]))
		err := sel(c, cgt.SubtractionGrundy, SubtractionGrundy)(list[uint32](a[0]), out)
		return one(showList(out)), err
	},
	"subtraction_period": func(a []string, c bool) ([]string, error) {
		m, p, err := sel(c, cgt.SubtractionPeriod, SubtractionPeriod)(list[uint32](a[0]))
		return []string{fmt.Sprint(m), fmt.Sprint(p)}, err
	},
	"octal_grundy": func(a []string, c bool) ([]string, error) {
		out := make([]uint32, u64(a[1]))
		err := sel(c, cgt.OctalGrundy, OctalGrundy)(a[0], out)
		return one(showList(out)), err
	},
	"octal_period": func(a []string, c bool) ([]string, error) {
		out := make([]uint32, u64(a[1]))
		n, p, ok, err := sel(c, cgt.OctalPeriod, OctalPeriod)(a[0], out)
		if !ok {
			return one("none"), err
		}
		return []string{fmt.Sprint(n), fmt.Sprint(p)}, err
	},
	"blue_red_string_value": func(a []string, c bool) ([]string, error) {
		v, err := sel(c, cgt.BlueRedStringValue, BlueRedStringValue)(colors(a[0]))
		return one(v), err
	},
	"green_tree_value": func(a []string, c bool) ([]string, error) {
		v, err := sel(c, cgt.GreenTreeValue, GreenTreeValue)(list[uint32](a[0]))
		return one(v), err
	},
	"simplest_between": func(a []string, c bool) ([]string, error) {
		v, err := sel(c, cgt.SimplestBetween, SimplestBetween)(optDy(a[0]), optDy(a[1]))
		return one(v), err
	},
	"sign_expansion": func(a []string, c bool) ([]string, error) {
		out := make([]int8, u64(a[1]))
		n, err := sel(c, cgt.SignExpansion, SignExpansion)(dy(a[0]), out)
		if err != nil {
			return nil, err
		}
		return one(fmt.Sprint(n, out[:n])), nil
	},
	"from_sign_expansion": func(a []string, c bool) ([]string, error) {
		text := "-"
		if len(a) != 0 {
			text = a[0]
		}
		v, err := sel(c, cgt.FromSignExpansion, FromSignExpansion)(signs(text))
		return one(v), err
	},
	"canonical_options": func(a []string, c bool) ([]string, error) {
		l, h := sel(c, cgt.CanonicalOptions, CanonicalOptions)(dy(a[0]))
		return []string{showOpt(l), showOpt(h)}, nil
	},
	"thermograph_of_number": func(a []string, c bool) ([]string, error) {
		if c {
			g, err := ThermographOfNumber(dy(a[0]))
			return thermoFields(g), err
		}
		g, err := cgt.ThermographOfNumber(dy(a[0]))
		return thermoFields(g), err
	},
}

// oracleKnown lists the functions whose output text is the format of the
// oracle column of the fixture; the others are compared with pure Go only.
var oracleKnown = []string{
	"nim_product", "nim_square", "nim_power", "nim_inverse", "nim_sqrt", "nim_trace", "nim_order",
	"wythoff_pair", "is_wythoff_p_position", "birthday", "subtraction_grundy", "subtraction_period",
	"octal_grundy", "blue_red_string_value", "green_tree_value", "simplest_between",
}

func TestAgreementWithPureGoOnEveryFixtureRow(t *testing.T) {
	table, err := fixture.Read(fixturePath)
	if err != nil {
		t.Fatal(err)
	}
	col := map[string]int{}
	for _, name := range []string{"function", "case", "args", "error", "o"} {
		if col[name] = table.Col(name); col[name] < 0 {
			t.Fatalf("no column %s", name)
		}
	}
	rows, equal := map[string]int{}, 0
	for _, row := range table.Rows {
		body, ok := cases[row[col["function"]]]
		if !ok {
			continue
		}
		name, args := row[col["function"]], fields(row[col["args"]])
		at := fmt.Sprintf("%s case=%s args=%s", name, row[col["case"]], row[col["args"]])
		rows[name]++
		want, gerr := body(args, false)
		got, cerr := body(args, true)
		if errKind(gerr) != errKind(cerr) {
			t.Errorf("%s: pure Go error %v, cgo error %v", at, gerr, cerr)
			continue
		}
		if gerr != nil {
			continue
		}
		if !slices.Equal(want, got) {
			t.Errorf("%s: pure Go %v, cgo %v", at, want, got)
			continue
		}
		equal++
		if slices.Contains(oracleKnown, name) && strings.Join(got, ";") != row[col["o"]] {
			t.Errorf("%s: cgo %v, oracle %s", at, got, row[col["o"]])
		}
	}
	for name := range cases {
		if rows[name] == 0 {
			t.Errorf("no fixture rows of %s", name)
		}
	}
	t.Logf("rows with equal bits (value rows): %d of %d", equal, len(rows))
}

func TestInvalidInputsHaveTheTypeAndNameOfPackageCgt(t *testing.T) {
	_, e1 := cgt.NimInverse(0)
	_, e2 := NimInverse(0)
	_, f1 := cgt.MooreNimIsPPosition([]uint64{1}, 0)
	_, f2 := MooreNimIsPPosition([]uint64{1}, 0)
	_, g1, g2 := cgt.SubtractionPeriod(nil)
	_, h1, h2 := SubtractionPeriod(nil)
	_ = g1
	_ = h1
	k1 := cgt.OctalGrundy("07", make([]uint32, 3))
	k2 := OctalGrundy("07", make([]uint32, 3))
	n1 := cgt.OctalGrundy("0.7\x00", make([]uint32, 3))
	n2 := OctalGrundy("0.7\x00", make([]uint32, 3))
	_, p1 := cgt.SimplestBetween(optDy("3"), optDy("3"))
	_, p2 := SimplestBetween(optDy("3"), optDy("3"))
	for i, pair := range [][2]error{{e1, e2}, {f1, f2}, {g2, h2}, {k1, k2}, {n1, n2}, {p1, p2}} {
		var a, b *cgt.InvalidInputError
		if !errors.As(pair[0], &a) || !errors.As(pair[1], &b) || a.Name != b.Name || !errors.Is(pair[1], cgt.ErrInvalidInput) {
			t.Errorf("pair %d: pure Go %v, cgo %v", i, pair[0], pair[1])
		}
	}
}

func TestEightGoroutinesEachGetTheirOwnResult(t *testing.T) {
	var wg sync.WaitGroup
	for g := range uint64(8) {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := range uint64(300) {
				x := g*1000 + i
				switch g % 4 {
				case 0: // invalid input of nim_inverse
					_, err := NimInverse(0)
					var e *cgt.InvalidInputError
					if !errors.As(err, &e) || e.Name != "a" {
						t.Errorf("goroutine %d: want invalid a, got %v", g, err)
					}
				case 1: // valid nim_product
					if got, want := NimProduct(x, x+7), cgt.NimProduct(x, x+7); got != want {
						t.Errorf("goroutine %d: nim_product %d, want %d", g, got, want)
					}
				case 2: // invalid parent list, then a valid one
					_, err := GreenTreeValue([]uint32{0, 2})
					var e *cgt.InvalidInputError
					if !errors.As(err, &e) || e.Name != "parent" {
						t.Errorf("goroutine %d: want invalid parent, got %v", g, err)
					}
					if v, err := GreenTreeValue([]uint32{0, 0, 1}); err != nil {
						t.Errorf("goroutine %d: green_tree_value: %v", g, err)
					} else if want, werr := cgt.GreenTreeValue([]uint32{0, 0, 1}); werr != nil || v != want {
						t.Errorf("goroutine %d: green_tree_value %d, want %d (error %v)", g, v, want, werr)
					}
				default: // valid blue-red string of changing length
					blue := make([]bool, 0, 8)
					for j := range i % 9 {
						blue = append(blue, (j+g)%2 == 0)
					}
					got, err := BlueRedStringValue(blue)
					want, werr := cgt.BlueRedStringValue(blue)
					if err != nil || werr != nil || got != want {
						t.Errorf("goroutine %d: blue_red %v %v, want %v %v", g, got, err, want, werr)
					}
				}
			}
		}()
	}
	wg.Wait()
}

// firstGood returns the fields of the first row of a function without an error.
func firstGood(b *testing.B, function string) []string {
	b.Helper()
	table, err := fixture.Read(fixturePath)
	if err != nil {
		b.Fatal(err)
	}
	f, e, a := table.Col("function"), table.Col("error"), table.Col("args")
	for _, row := range table.Rows {
		if row[f] == function && row[e] == "-" {
			return fields(row[a])
		}
	}
	b.Fatalf("no good row of %s", function)
	return nil
}

func benchThermograph(b *testing.B, c bool) {
	x := dy(firstGood(b, "thermograph_of_number")[0])
	b.ResetTimer()
	for range b.N {
		var err error
		if c {
			_, err = ThermographOfNumber(x)
		} else {
			_, err = cgt.ThermographOfNumber(x)
		}
		if err != nil {
			b.Fatal(err)
		}
	}
}

func benchBlueRed(b *testing.B, c bool) {
	blue := colors(firstGood(b, "blue_red_string_value")[0])
	b.ResetTimer()
	for range b.N {
		var err error
		if c {
			_, err = BlueRedStringValue(blue)
		} else {
			_, err = cgt.BlueRedStringValue(blue)
		}
		if err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkThermographOfNumberGo(b *testing.B) {
	benchThermograph(b, false)
}

func BenchmarkThermographOfNumberCgo(b *testing.B) {
	benchThermograph(b, true)
}

func BenchmarkBlueRedStringValueGo(b *testing.B) {
	benchBlueRed(b, false)
}

func BenchmarkBlueRedStringValueCgo(b *testing.B) {
	benchBlueRed(b, true)
}

// freshPath holds oracle points that exact.tsv does not hold
// (generated by tools/sverif/fresh_points.py).
const freshPath = "../../tests/sverif/generated/fresh_points.tsv"

// freshText runs one case and prints it in the oracle text of fresh_points.tsv.
func freshText(name string, args []string, c bool) string {
	got, err := cases[name](args, c)
	switch {
	case errors.Is(err, cgt.ErrNoValue):
		return "error:NoValue"
	case errors.Is(err, cgt.ErrInvalidInput):
		return "error:InvalidInput"
	case err != nil:
		return "error:" + errKind(err)
	}
	return strings.Join(got, ";")
}

// freshRows gives the rows of the fresh file whose function has an oracle text form here.
func freshRows(t *testing.T) [][3]string {
	data, err := os.ReadFile(freshPath)
	if err != nil {
		t.Fatal(err)
	}
	known := append(slices.Clone(oracleKnown), "wythoff_winning_move", "nim_winning_move")
	var rows [][3]string
	for _, line := range strings.Split(strings.TrimRight(string(data), "\n"), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 4 {
			t.Fatalf("bad fresh line %q", line)
		}
		if slices.Contains(known, f[0]) {
			rows = append(rows, [3]string{f[0], f[1], f[2]})
		}
	}
	return rows
}

func TestFreshOraclePointsAgreeExactlyInPureGoAndCgo(t *testing.T) {
	rows := freshRows(t)
	if len(rows) < 60 {
		t.Fatalf("only %d fresh rows", len(rows))
	}
	seen := map[string]bool{}
	for _, r := range rows {
		seen[r[0]] = true
		for _, c := range []bool{false, true} {
			if got := freshText(r[0], fields(r[1]), c); got != r[2] {
				t.Errorf("%s(%s) cgo=%v: got %q, oracle %q", r[0], r[1], c, got, r[2])
			}
		}
	}
	for _, name := range []string{"nim_product", "wythoff_pair", "nim_winning_move", "birthday", "simplest_between"} {
		if !seen[name] {
			t.Errorf("no fresh rows of %s", name)
		}
	}
}

func TestCorruptedFreshExpectationIsRejected(t *testing.T) {
	for _, r := range freshRows(t) {
		if r[0] != "nim_product" {
			continue
		}
		corrupt := strconv.FormatUint(u64(r[2])^1, 10)
		for _, c := range []bool{false, true} {
			got := freshText(r[0], fields(r[1]), c)
			if got != r[2] || got == corrupt {
				t.Fatalf("cgo=%v: got %q, oracle %q, corrupt %q", c, got, r[2], corrupt)
			}
		}
		return
	}
	t.Fatal("no nim_product fresh row")
}

// TestStatusKindsMapToDocumentedErrors covers the two kinds the 25-function surface can
// return: 1 is InvalidInputError (errors.Is ErrInvalidInput), 2 is NoValueError (ErrNoValue).
// Kinds 3 (null pointer), 4 (panic) and 5 (unknown) cannot occur through these safe
// wrappers; call maps them to a generic error with the status, which no input reaches.
func TestStatusKindsMapToDocumentedErrors(t *testing.T) {
	_, inv := NimInverse(0)
	var ie *cgt.InvalidInputError
	if !errors.As(inv, &ie) || !errors.Is(inv, cgt.ErrInvalidInput) || errors.Is(inv, cgt.ErrNoValue) {
		t.Errorf("kind 1: %v", inv)
	}
	_, _, nv := WythoffPair(^uint64(0))
	var ne *cgt.NoValueError
	if !errors.As(nv, &ne) || !errors.Is(nv, cgt.ErrNoValue) || errors.Is(nv, cgt.ErrInvalidInput) {
		t.Errorf("kind 2: %v", nv)
	}
}
