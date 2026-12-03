package cgt

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cgt-rust/go/internal/fixture"
)

// fields splits semicolon fields; a dash means no fields.
func fields(field string) []string {
	if field == "-" {
		return nil
	}
	return strings.Split(field, ";")
}

type fixtureInteger interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | ~uintptr
}

// integer is the Rust int helper, renamed to preserve Go's builtin int type.
// Parsing honors the signedness and width of the destination type.
func integer[T fixtureInteger](field string) T {
	var zero T
	typ := reflect.TypeOf(zero)
	bits := typ.Bits()
	if typ.Kind() >= reflect.Uint && typ.Kind() <= reflect.Uintptr {
		v, err := strconv.ParseUint(field, 10, bits)
		if err != nil {
			panic(fmt.Sprintf("bad integer %q: %v", field, err))
		}
		return T(v)
	}
	v, err := strconv.ParseInt(field, 10, bits)
	if err != nil {
		panic(fmt.Sprintf("bad integer %q: %v", field, err))
	}
	return T(v)
}

// list parses comma-separated integers; empty means no values.
func list[T fixtureInteger](field string) []T {
	if field == "empty" {
		return nil
	}
	parts := strings.Split(field, ",")
	v := make([]T, len(parts))
	for i, p := range parts {
		v[i] = integer[T](p)
	}
	return v
}

// dyadic parses n or n/d using the exact public parser.
func dyadic(field string) Dyadic {
	v, err := ParseDyadic(field)
	if err != nil {
		panic(fmt.Sprintf("bad dyadic %q: %v", field, err))
	}
	return v
}

// optDyadic parses none as no bound.
func optDyadic(field string) *Dyadic {
	if field == "none" {
		return nil
	}
	v := dyadic(field)
	return &v
}

// signs maps + to 1, - to -1, all other characters to 0; empty means none.
func signs(field string) []int8 {
	if field == "empty" {
		return nil
	}
	var v []int8
	for _, c := range field {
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

// colors maps B to true and every other character to false; empty means none.
func colors(field string) []bool {
	if field == "empty" {
		return nil
	}
	var v []bool
	for _, c := range field {
		v = append(v, c == 'B')
	}
	return v
}

// GameTree is either a number (Number != nil) or lists of Left and Right options.
type GameTree struct {
	Number      *Dyadic
	Left, Right []GameTree
}

// game parses a number or nested {a,b|c}; empty option lists are allowed.
func game(field string) GameTree {
	pos := 0
	var node func() GameTree
	node = func() GameTree {
		if pos >= len(field) {
			panic("bad game: unexpected end")
		}
		if field[pos] != '{' {
			start := pos
			for pos < len(field) && !strings.ContainsRune(",|}", rune(field[pos])) {
				pos++
			}
			v := dyadic(field[start:pos])
			return GameTree{Number: &v}
		}
		pos++
		g, right := GameTree{}, false
		for pos < len(field) && field[pos] != '}' {
			switch field[pos] {
			case '|':
				right = true
				pos++
			case ',':
				pos++
			default:
				child := node()
				if right {
					g.Right = append(g.Right, child)
				} else {
					g.Left = append(g.Left, child)
				}
			}
		}
		if pos >= len(field) {
			panic("bad game: missing closing brace")
		}
		pos++
		return g
	}
	g := node()
	if pos != len(field) {
		panic(fmt.Sprintf("bad game %q", field))
	}
	return g
}

func one[T any](v T) []string { return []string{fmt.Sprint(v)} }

// showList formats comma-separated values, with empty for no values.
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

func showOpt(v *Dyadic) string {
	if v == nil {
		return "none"
	}
	return v.String()
}

func boolean(v bool) string { return strconv.FormatBool(v) }

type replayReporter interface {
	Helper()
	Errorf(string, ...any)
	Fatalf(string, ...any)
	Logf(string, ...any)
}

// Report counts rows, expected errors and route X checks. WorstError is the
// maximum number of unequal fields in a check (1 for an error-kind mismatch).
// All checks are exact text equality, as in the Rust helper: no tolerance.
type Report struct{ Rows, ErrorRows, XRows, WorstError int }

func errorOK(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(err, &invalid) && invalid.Name == name
	}
	return errors.Is(err, ErrNoValue)
}

// finish reports every failure in one Errorf whose message starts with failed rows.
func finish(t replayReporter, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
}

func replay(t replayReporter, function string, f func([]string) ([]string, error)) Report {
	t.Helper()
	return replayFile(t, "../tests/fixtures/exact.tsv", function, f)
}

func replayFile(t replayReporter, path, function string, f func([]string) ([]string, error)) Report {
	t.Helper()
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatalf("%v", err)
		return Report{}
	}
	cols := make([]int, 6)
	for i, c := range []string{"function", "case", "args", "error", "o", "x"} {
		cols[i] = table.Col(c)
		if cols[i] < 0 {
			t.Fatalf("%s: no column %s", path, c)
			return Report{}
		}
	}
	r := Report{}
	var failures []string
	for _, row := range table.Rows {
		if row[cols[0]] != function {
			continue
		}
		r.Rows++
		at := fmt.Sprintf("%s %s case=%s args=%s", path, function, row[cols[1]], row[cols[2]])
		got, err := f(fields(row[cols[2]]))
		if want := row[cols[3]]; want != "-" {
			r.ErrorRows++
			if !errorOK(want, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v, %v", at, want, got, err))
				r.WorstError = max(r.WorstError, 1)
			}
			continue
		}
		failures = append(failures, replayValues(&r, at, got, err, [2]string{row[cols[4]], row[cols[5]]})...)
	}
	if r.Rows == 0 {
		failures = append(failures, fmt.Sprintf("%s: no rows of %s", path, function))
		r.WorstError = 1
	}
	finish(t, failures)
	t.Logf("%s %s: %+v", path, function, r)
	return r
}

func replayValues(r *Report, at string, got []string, err error, oracles [2]string) []string {
	if err != nil {
		r.WorstError = max(r.WorstError, 1)
		return []string{fmt.Sprintf("%s: expected a value, got %v", at, err)}
	}
	var failures []string
	for i, want := range oracles {
		route := "O"
		if i == 1 {
			if want == "-" {
				continue
			}
			route = "X"
			r.XRows++
		}
		if n := unequalFields(got, fields(want)); n > 0 {
			failures = append(failures, fmt.Sprintf("%s: route %s: got %v, oracle %s", at, route, got, want))
			r.WorstError = max(r.WorstError, n)
		}
	}
	return failures
}

func unequalFields(got, want []string) int {
	n := max(len(got), len(want)) - min(len(got), len(want))
	for i := 0; i < min(len(got), len(want)); i++ {
		if got[i] != want[i] {
			n++
		}
	}
	return n
}

// replayUnary and replayBinary adapt typed argument shapes to the common replay.
// Multi-field outputs can use replay directly and return formatted fields.
func replayUnary[A, R any](t replayReporter, name string, parse func(string) A, f func(A) (R, error)) Report {
	t.Helper()
	return replay(t, name, func(a []string) ([]string, error) { v, e := f(parse(a[0])); return one(v), e })
}

func replayBinary[A, B, R any](t replayReporter, name string, pa func(string) A, pb func(string) B, f func(A, B) (R, error)) Report {
	t.Helper()
	return replay(t, name, func(a []string) ([]string, error) { v, e := f(pa(a[0]), pb(a[1])); return one(v), e })
}

func graphEdges(field string) [][2]uint32 {
	if field == "empty" {
		return nil
	}
	var edges [][2]uint32
	for _, part := range strings.Split(field, ",") {
		u, v, ok := strings.Cut(part, "-")
		if !ok {
			panic("bad graph edge")
		}
		edges = append(edges, [2]uint32{integer[uint32](u), integer[uint32](v)})
	}
	return edges
}

// captureReplay checks failure diagnostics without marking the enclosing test failed.
type captureReplay struct {
	*testing.T
	messages []string
}

func (c *captureReplay) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}

func TestReplayGuards(t *testing.T) {
	for _, mode := range []string{"changed", "missing", "wrong-kind", "wrong-name", "extra-field", "missing-field", "unexpected-error"} {
		t.Run(mode, func(t *testing.T) {
			c := &captureReplay{T: t}
			name := "blue_red_string_value"
			if mode == "missing" {
				name = "absent_function"
			}
			r := replay(c, name, func(a []string) ([]string, error) {
				v, err := BlueRedStringValue(colors(a[0]))
				switch mode {
				case "changed":
					if err == nil {
						changed := math.Ldexp(float64(v.Numerator()), -int(v.Exponent())) * (1 + 1e-6)
						return one(strconv.FormatFloat(changed, 'g', -1, 64)), nil
					}
				case "wrong-kind":
					if err != nil {
						return nil, &InvalidInputError{Name: "blue", Reason: "test"}
					}
				case "wrong-name":
					return nil, &InvalidInputError{Name: "wrong", Reason: "test"}
				case "extra-field":
					return []string{v.String(), "extra"}, err
				case "missing-field":
					return nil, err
				case "unexpected-error":
					return nil, ErrNoValue
				}
				return one(v), err
			})
			if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") || r.WorstError == 0 {
				t.Fatalf("guard accepted %s: %+v %v", mode, r, c.messages)
			}
		})
	}
	if errorOK("InvalidInput:parent", &InvalidInputError{Name: "edges"}) || errorOK("NoValue", nil) || !errorOK("NoValue", fmt.Errorf("wrapped: %w", ErrNoValue)) {
		t.Fatal("error matching")
	}
}

func TestReplayParsersAndFormatters(t *testing.T) {
	if len(fields("-")) != 0 || !reflect.DeepEqual(fields("1;2"), []string{"1", "2"}) || integer[uint64]("18446744073709551615") != ^uint64(0) {
		t.Fatal("fields or integer")
	}
	if !reflect.DeepEqual(list[uint32]("1,3,4"), []uint32{1, 3, 4}) || len(list[uint32]("empty")) != 0 {
		t.Fatal("list")
	}
	if dyadic("-6/8").String() != "-3/4" || optDyadic("none") != nil || showOpt(optDyadic("1")) != "1" {
		t.Fatal("dyadic")
	}
	if !reflect.DeepEqual(signs("+-x"), []int8{1, -1, 0}) || len(signs("empty"))+len(colors("empty")) != 0 || !reflect.DeepEqual(colors("BRx"), []bool{true, false, false}) {
		t.Fatal("signs or colors")
	}
}

func TestReplayGameAndFormatters(t *testing.T) {
	g := game("{1/2,{0|0}|}")
	if len(g.Left) != 2 || len(g.Right) != 0 || *g.Left[0].Number != dyadic("1/2") || *g.Left[1].Left[0].Number != (Dyadic{}) || *g.Left[1].Right[0].Number != (Dyadic{}) {
		t.Fatal("game")
	}
	if !reflect.DeepEqual(one(7), []string{"7"}) || showList([]uint32{}) != "empty" || showList([]int{1, 2}) != "1,2" || showOpt(nil) != "none" || boolean(true) != "true" || boolean(false) != "false" {
		t.Fatal("formatters")
	}
	finish(t, nil)
}

func TestReplayMalformedInputs(t *testing.T) {
	for _, f := range []func(){func() { integer[uint8]("256") }, func() { integer[int8]("128") }, func() { integer[uint32]("-1") }, func() { dyadic("1/3") }, func() { game("{0|0") }, func() { game("0x") }, func() { game("0;1") }, func() { graphEdges("1") }} {
		func() {
			defer func() {
				if recover() == nil {
					t.Error("accepted malformed input")
				}
			}()
			f()
		}()
	}
}

func TestReplayBinaryAndErrorNames(t *testing.T) {
	c := &captureReplay{T: t}
	calls := 0
	r := replayBinary(c, "nim_product", integer[uint64], integer[uint64], func(a, b uint64) (uint64, error) {
		calls++
		return a ^ b, nil
	})
	if calls != r.Rows || calls == 0 || len(c.messages) != 1 {
		t.Fatal("binary adapter did not check every row")
	}
	c.messages = nil
	r = replayUnary(c, "green_tree_value", list[uint32], func(p []uint32) (uint64, error) {
		v, err := GreenTreeValue(p)
		if err != nil {
			err = &InvalidInputError{Name: "edges", Reason: "test"}
		}
		return v, err
	})
	if r.Rows != 33 || r.ErrorRows != 3 || r.WorstError != 1 || len(c.messages) != 1 || !strings.Contains(c.messages[0], "expected InvalidInput:parent") {
		t.Fatal("wrong input name accepted")
	}
}
