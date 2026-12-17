package cgt

import (
	"errors"
	"reflect"
	"slices"
	"strings"
	"testing"
)

// thermographDyadic makes every arithmetic failure fail the test immediately.
func thermographDyadic(v Dyadic, err error) Dyadic {
	if err != nil {
		panic(err)
	}
	return v
}

func buildThermograph(g GameTree) (Thermograph, error) {
	if g.Number != nil {
		return ThermographOfNumber(*g.Number)
	}
	sides := [2][]Thermograph{}
	for i, opts := range [2][]GameTree{g.Left, g.Right} {
		for _, o := range opts {
			v, err := buildThermograph(o)
			if err != nil {
				return Thermograph{}, err
			}
			sides[i] = append(sides[i], v)
		}
	}
	return NewThermograph(sides[0], sides[1])
}

func thermographFields(g *Thermograph) []string {
	wall := func(w [][2]Dyadic) string {
		out := make([]string, 0, len(w))
		for _, p := range w {
			out = append(out, p[0].String()+":"+p[1].String())
		}
		return strings.Join(out, ",")
	}
	return []string{g.Mast().String(), g.Temperature().String(), wall(g.LeftWall()), wall(g.RightWall())}
}

func TestThermographValueStaysSmall(t *testing.T) {
	// gocritic hugeParam flags a value at 80 bytes. Mast and the wall methods keep
	// a Thermograph receiver so the value method set stays unchanged.
	if n := reflect.TypeOf(Thermograph{}).Size(); n >= 80 {
		t.Fatalf("Thermograph value is %d bytes", n)
	}
}

func TestThermographReplay(t *testing.T) {
	for _, tc := range []struct {
		name       string
		rows, errs int
	}{
		{"thermograph_of_number", 16, 0}, {"thermograph", 30, 5},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay(t, tc.name, func(a []string) ([]string, error) {
				var g Thermograph
				var err error
				if tc.name == "thermograph" {
					g, err = buildThermograph(game(a[0]))
				} else {
					g, err = ThermographOfNumber(dyadic(a[0]))
				}
				return thermographFields(&g), err
			})
			t.Logf("%s: %+v", tc.name, r)
			if r.Rows != tc.rows || r.ErrorRows != tc.errs {
				t.Fatal(r)
			}
		})
	}
}

func TestThermographNumberOptions(t *testing.T) {
	for a := int64(-8); a <= 8; a++ {
		for b := int64(-8); b < a; b++ {
			x := thermographDyadic(NewDyadic(a, 1))
			y := thermographDyadic(NewDyadic(b, 1))
			l, err := ThermographOfNumber(x)
			if err != nil {
				t.Fatal(err)
			}
			r, err := ThermographOfNumber(y)
			if err != nil {
				t.Fatal(err)
			}
			g, err := NewThermograph([]Thermograph{l}, []Thermograph{r})
			sum := thermographDyadic(x.TryAdd(y))
			mean := thermographDyadic(sum.TryHalf())
			diff := thermographDyadic(x.TrySub(y))
			temp := thermographDyadic(diff.TryHalf())
			if err != nil || g.Mast() != mean || g.Temperature() != temp {
				t.Fatal(x, y, g, err)
			}
		}
	}
}

func TestThermographOfNumberProperties(t *testing.T) {
	for m := int64(-40); m <= 40; m++ {
		for k := uint32(1); k <= 4; k++ {
			x := thermographDyadic(NewDyadic(m, k))
			g, err := ThermographOfNumber(x)
			temp := thermographDyadic(NewDyadic(-1, x.Exponent()))
			if err != nil || g.Mast() != x || g.Temperature() != temp {
				t.Fatal(x, g, err)
			}
			if x.IsInteger() && (len(g.LeftWall()) != 1 || len(g.RightWall()) != 1) {
				t.Fatal(g)
			}
		}
	}
}

func negateThermographGame(g GameTree) GameTree {
	if g.Number != nil {
		n := thermographDyadic(g.Number.TryNeg())
		return GameTree{Number: &n}
	}
	n := GameTree{}
	for _, o := range g.Right {
		n.Left = append(n.Left, negateThermographGame(o))
	}
	for _, o := range g.Left {
		n.Right = append(n.Right, negateThermographGame(o))
	}
	return n
}

func thermographTestAt(w [][2]Dyadic, t Dyadic) Dyadic {
	for i, p := range w {
		if t.Cmp(p[0]) <= 0 {
			if i == 0 {
				return p[1]
			}
			q := w[i-1]
			d := thermographDyadic(t.TrySub(q[0]))
			switch p[1].Cmp(q[1]) {
			case 1:
				v := thermographDyadic(q[1].TryAdd(d))
				return v
			case -1:
				v := thermographDyadic(q[1].TrySub(d))
				return v
			default:
				return q[1]
			}
		}
	}
	return w[len(w)-1][1]
}

func TestThermographWallsAndNegativeGameMirrors(t *testing.T) {
	for _, text := range []string{"{3|1}", "{{3|1}|-2}", "{10|{2|-6}}", "{{{6|4}|2}|-3}", "{7/8|{1/4|-3/4}}"} {
		game := game(text)
		g, err := buildThermograph(game)
		if err != nil {
			t.Fatal(err)
		}
		n, err := buildThermograph(negateThermographGame(game))
		if err != nil {
			t.Fatal(err)
		}
		neg := thermographDyadic(g.Mast().TryNeg())
		if n.Mast() != neg || n.Temperature() != g.Temperature() {
			t.Fatal(text, g, n)
		}
		for _, side := range [][2][][2]Dyadic{{g.LeftWall(), n.RightWall()}, {g.RightWall(), n.LeftWall()}} {
			want := slices.Clone(side[0])
			for i, p := range want {
				if thermographTestAt(g.LeftWall(), p[0]).Cmp(thermographTestAt(g.RightWall(), p[0])) < 0 {
					t.Fatal(text, p)
				}
				want[i][1] = thermographDyadic(p[1].TryNeg())
			}
			if !slices.Equal(want, side[1]) {
				t.Fatal(text, want, side[1])
			}
		}
	}
}

func TestNewThermographErrorsAndWallOwnership(t *testing.T) {
	g, err := ThermographOfNumber(Dyadic{})
	if err != nil {
		t.Fatal(err)
	}
	for _, tc := range []struct {
		l, r []Thermograph
		name string
	}{
		{nil, nil, "left"}, {nil, []Thermograph{g}, "left"}, {[]Thermograph{g}, nil, "right"},
	} {
		_, newErr := NewThermograph(tc.l, tc.r)
		var invalid *InvalidInputError
		if !errors.As(newErr, &invalid) || invalid.Name != tc.name {
			t.Fatal(newErr)
		}
	}
	for _, text := range []string{"{-5|5}", "{{1|0}|{1|0}}"} {
		_, buildErr := buildThermograph(game(text))
		var noValue *NoValueError
		if !errors.As(buildErr, &noValue) {
			t.Fatal(text, buildErr)
		}
	}
	// LS(-1) = MaxInt64 + 1 overflows before the right scaffold is evaluated.
	large, err := ThermographOfNumber(DyadicFromInt(9223372036854775807))
	if err != nil {
		t.Fatal(err)
	}
	_, err = NewThermograph([]Thermograph{large}, []Thermograph{g})
	var noValue *NoValueError
	if !errors.As(err, &noValue) {
		t.Fatal(err)
	}
	for _, wall := range [][][2]Dyadic{g.LeftWall(), g.RightWall()} {
		wall[0][1] = DyadicFromInt(7)
	}
	if g.LeftWall()[0][1] != (Dyadic{}) || g.RightWall()[0][1] != (Dyadic{}) {
		t.Fatal("mutable wall alias")
	}
}
