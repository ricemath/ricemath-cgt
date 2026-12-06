package cgt

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func TestWythoffPairReplay(t *testing.T) {
	for _, tc := range []struct {
		name       string
		rows, errs int
	}{
		{"wythoff_pair", 32, 3}, {"is_wythoff_p_position", 206, 0}, {"wythoff_winning_move", 206, 0},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay(t, tc.name, func(a []string) ([]string, error) {
				x := integer[uint64](a[0])
				if tc.name == "wythoff_pair" {
					l, h, err := WythoffPair(x)
					return []string{one(l)[0], one(h)[0]}, err
				}
				y := integer[uint64](a[1])
				if tc.name == "is_wythoff_p_position" {
					return one(IsWythoffPPosition(x, y)), nil
				}
				l, h, ok := WythoffWinningMove(x, y)
				if !ok {
					return one("none"), nil
				}
				return []string{one(l)[0], one(h)[0]}, nil
			})
			t.Logf("%s: %+v", tc.name, r)
			if r.Rows != tc.rows || r.ErrorRows != tc.errs {
				t.Fatal(r)
			}
		})
	}
}

func TestWythoffPairComplementaryPairs(t *testing.T) {
	var counts [6000]uint8
	for k := uint64(1); k <= 2000; k++ {
		a, b, err := WythoffPair(k)
		if err != nil || b-a != k {
			t.Fatal(k, a, b, err)
		}
		for _, v := range []uint64{a, b} {
			if v < uint64(len(counts)) {
				counts[v]++
			}
		}
	}
	limit, _, err := WythoffPair(2000)
	if err != nil {
		t.Fatal(err)
	}
	for v, count := range counts {
		if v > 0 && ((v <= 3000 && count > 1) || (uint64(v) < limit && count != 1)) {
			t.Fatal(v, count)
		}
	}
}

func wythoffLegal(a, b, x, y uint64) bool {
	return x <= a && y <= b && (x != a || y != b) && (x == a || y == b || a-x == b-y)
}

func TestWythoffWinningMoveSmallPositionsAndBestMoves(t *testing.T) {
	// Classify destinations once so the exhaustive legal-move check stays small.
	var p [40][40]bool
	for a := uint64(0); a < 40; a++ {
		for b := uint64(0); b < 40; b++ {
			p[a][b] = IsWythoffPPosition(a, b)
		}
	}
	for a := uint64(0); a < 40; a++ {
		for b := uint64(0); b < 40; b++ {
			var u, v uint64
			found := false
			for x := uint64(0); x <= a; x++ {
				for y := uint64(0); y <= b; y++ {
					if wythoffLegal(a, b, x, y) && p[x][y] && (!found || x+y > u+v || (x+y == u+v && x > u)) {
						u, v, found = x, y, true
					}
				}
			}
			x, y, ok := WythoffWinningMove(a, b)
			if x != u || y != v || ok != found || ok == p[a][b] || p[a][b] != p[b][a] {
				t.Fatal(a, b, x, y, ok, u, v, found)
			}
		}
	}
}

func TestWythoffPairFullWidthBoundaries(t *testing.T) {
	_, _, err := WythoffPair(math.MaxUint64)
	var noValue *NoValueError
	if !errors.As(err, &noValue) {
		t.Fatal(err)
	}
	for _, p := range [][2]uint64{{0, math.MaxUint64}, {math.MaxUint64, 0}, {math.MaxUint64, math.MaxUint64}, {math.MaxUint64 - 1, math.MaxUint64}, {1, math.MaxUint64}} {
		a, b := p[0], p[1]
		x, y, ok := WythoffWinningMove(a, b)
		if !ok || !wythoffLegal(a, b, x, y) || !IsWythoffPPosition(x, y) || IsWythoffPPosition(a, b) != IsWythoffPPosition(b, a) {
			t.Fatal(p, x, y, ok)
		}
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"blue_red_string_value": BlueRedStringValue, "green_tree_value": GreenTreeValue, "green_graph_value": GreenGraphValue,
		"nim_product": NimProduct, "nim_square": NimSquare, "nim_power": NimPower, "nim_inverse": NimInverse,
		"nim_sqrt": NimSqrt, "nim_trace": NimTrace, "nim_order": NimOrder, "nim_discrete_log": NimDiscreteLog, "nim_is_primitive": NimIsPrimitive,
		"nim_product_128": NimProduct128, "nim_square_128": NimSquare128, "nim_power_128": NimPower128, "nim_inverse_128": NimInverse128,
		"nim_winning_move": NimWinningMove, "misere_nim_is_p_position": MisereNimIsPPosition, "moore_nim_is_p_position": MooreNimIsPPosition,
		"staircase_nim_winning_move": StaircaseNimWinningMove, "lasker_nim_grundy": LaskerNimGrundy, "lasker_nim_is_p_position": LaskerNimIsPPosition,
		"octal_grundy": OctalGrundy, "octal_period": OctalPeriod, "hex_grundy": HexGrundy,
		"subtraction_grundy": SubtractionGrundy, "subtraction_period": SubtractionPeriod,
		"birthday": Birthday, "simplest_between": SimplestBetween, "sign_expansion": SignExpansion, "from_sign_expansion": FromSignExpansion, "canonical_options": CanonicalOptions,
		"thermograph_of_number": ThermographOfNumber, "thermograph": NewThermograph,
		"wythoff_pair": WythoffPair, "is_wythoff_p_position": IsWythoffPPosition, "wythoff_winning_move": WythoffWinningMove,
	}
	seen := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)\(`)
	for _, module := range []string{"hackenbush", "nim", "nimfield", "nimpos", "octal", "subtraction", "surreal", "thermograph", "wythoff"} {
		data, err := fs.ReadFile(os.DirFS("../src"), module+".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			seen[name] = true
			f, ok := ports[name]
			if !ok || reflect.TypeOf(f).Kind() != reflect.Func {
				t.Errorf("no Go function for %s", name)
			}
		}
	}
	for name := range ports {
		if !seen[name] {
			t.Errorf("no Rust function for %s", name)
		}
	}
	if len(ports) != 37 {
		t.Fatal(len(ports))
	}
}
