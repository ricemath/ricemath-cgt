package cgt

import "slices"

// Thermograph holds the mast LS(T), temperature T >= -1 and scaffold walls.
// All coordinates are exact game-value units; construction can return errors.
// The walls are pointed-to arrays so a Thermograph value stays small enough to
// pass by value; constructors do not write a wall after they return it.
type Thermograph struct {
	mast, temp  Dyadic
	left, right *[32][2]Dyadic
	nl, nr      int
}

// Mast returns LS(T), the mean in game-value units. Errors: none.
func (g Thermograph) Mast() Dyadic { return g.mast }

// Temperature returns the first T with LS(T) <= RS(T), in game-value units.
// Numbers m/2^k have T = -1/2^k. Errors: none.
func (g Thermograph) Temperature() Dyadic { return g.temp }

// LeftWall returns independent [t,LS(t)] points from -1 to T, in game-value
// units; interpolate linearly, then use Mast above T. Errors: none.
func (g Thermograph) LeftWall() [][2]Dyadic { return cloneWall(g.left, g.nl) }

// RightWall returns independent [t,RS(t)] points from -1 to T, in game-value
// units; interpolate linearly, then use Mast above T. Errors: none.
func (g Thermograph) RightWall() [][2]Dyadic { return cloneWall(g.right, g.nr) }

// cloneWall copies the first n points. A nil wall matches the empty embedded array.
func cloneWall(w *[32][2]Dyadic, n int) [][2]Dyadic {
	if w == nil || n <= 0 {
		return slices.Clone([][2]Dyadic{})
	}
	return slices.Clone(w[:n])
}

// thermoCalc retains the first arithmetic error in evaluation order.
type thermoCalc struct{ err error }

func (c *thermoCalc) value(d Dyadic, err error) Dyadic {
	if c.err == nil {
		c.err = err
	}
	return d
}

func (c *thermoCalc) add(a, b Dyadic) Dyadic {
	if c.err != nil {
		return Dyadic{}
	}
	return c.value(a.TryAdd(b))
}

func (c *thermoCalc) sub(a, b Dyadic) Dyadic {
	if c.err != nil {
		return Dyadic{}
	}
	return c.value(a.TrySub(b))
}

func (c *thermoCalc) half(a Dyadic) Dyadic {
	if c.err != nil {
		return Dyadic{}
	}
	return c.value(a.TryHalf())
}

func (c *thermoCalc) fail(reason string) {
	if c.err == nil {
		c.err = &NoValueError{Reason: reason}
	}
}

func (g *Thermograph) side(left bool) [][2]Dyadic {
	w, n := g.left, g.nl
	if left {
		w, n = g.right, g.nr
	}
	if w == nil || n <= 0 {
		return [][2]Dyadic{}
	}
	return w[:n]
}

func (c *thermoCalc) wall(points [][2]Dyadic, t Dyadic) Dyadic {
	for i, p := range points {
		if t.Cmp(p[0]) <= 0 {
			if i == 0 {
				return p[1]
			}
			q := points[i-1]
			d := c.sub(t, q[0])
			switch p[1].Cmp(q[1]) {
			case 1:
				return c.add(q[1], d)
			case -1:
				return c.sub(q[1], d)
			default:
				return q[1]
			}
		}
	}
	if len(points) == 0 {
		c.fail("empty wall")
		return Dyadic{}
	}
	return points[len(points)-1][1]
}

func (c *thermoCalc) line(g *Thermograph, left bool, t Dyadic) Dyadic {
	v := c.wall(g.side(left), t)
	if left {
		return c.sub(v, t)
	}
	return c.add(v, t)
}

func thermoBetter(a, b Dyadic, left bool) bool {
	if left {
		return a.Cmp(b) > 0
	}
	return a.Cmp(b) < 0
}

func (c *thermoCalc) scaffold(opts []Thermograph, left bool, t Dyadic) Dyadic {
	var best Dyadic
	for i := range opts {
		v := c.line(&opts[i], left, t)
		if i == 0 || thermoBetter(v, best, left) {
			best = v
		}
	}
	if len(opts) == 0 {
		c.fail("no options")
	}
	return best
}

func (c *thermoCalc) crossing(opts []Thermograph, left bool, a, b Dyadic) (Dyadic, bool) {
	var values [2]Dyadic
	var found [2]bool
	for i := range opts {
		va := c.line(&opts[i], left, a)
		vb := c.line(&opts[i], left, b)
		slot := 1
		if va == vb {
			slot = 0
		}
		if !found[slot] || thermoBetter(va, values[slot], left) {
			values[slot] = va
			found[slot] = true
		}
	}
	if !found[0] || !found[1] {
		return Dyadic{}, false
	}
	var gap Dyadic
	if left {
		gap = c.sub(values[1], values[0])
	} else {
		gap = c.sub(values[0], values[1])
	}
	if gap.Cmp(Dyadic{}) <= 0 {
		return Dyadic{}, false
	}
	t := c.add(a, gap)
	return t, t.Cmp(b) < 0
}

func (c *thermoCalc) pushTime(ts []Dyadic, v Dyadic) []Dyadic {
	if len(ts) == 1024 {
		c.fail("too many times")
		return ts
	}
	return append(ts, v)
}

func thermoNormalize(ts []Dyadic) []Dyadic {
	slices.SortFunc(ts, func(a, b Dyadic) int { return a.Cmp(b) })
	return slices.Compact(ts)
}

func (c *thermoCalc) times(left, right []Thermograph) []Dyadic {
	ts := []Dyadic{DyadicFromInt(-1)}
	for side, opts := range [2][]Thermograph{left, right} {
		for i := range opts {
			for _, p := range opts[i].side(side == 0) {
				ts = c.pushTime(ts, p[0])
			}
		}
	}
	ts = thermoNormalize(ts)
	base := len(ts)
	for i := 1; i < base; i++ {
		a, b := ts[i-1], ts[i]
		for side, opts := range [2][]Thermograph{left, right} {
			if t, ok := c.crossing(opts, side == 0, a, b); ok {
				ts = c.pushTime(ts, t)
			}
		}
	}
	return thermoNormalize(ts)
}

func (c *thermoCalc) point(w *[32][2]Dyadic, n *int, t, v Dyadic) {
	if *n >= 2 && w[*n-1][1].Cmp(w[*n-2][1]) == v.Cmp(w[*n-1][1]) {
		*n--
	}
	if *n == len(w) {
		c.fail("wall too long")
		return
	}
	w[*n] = [2]Dyadic{t, v}
	*n++
}

// ThermographOfNumber constructs x = {x-1/2^k | x+1/2^k}, with integer
// mast x from t = -1. Coordinates are game-value units. Errors: *NoValueError
// for unrepresentable intermediate dyadics; recursive options are checked left first.
func ThermographOfNumber(x Dyadic) (Thermograph, error) {
	if x.IsInteger() {
		temp := DyadicFromInt(-1)
		wall := [32][2]Dyadic{{temp, x}}
		left, right := wall, wall
		g := Thermograph{mast: x, temp: temp, left: &left, right: &right, nl: 1, nr: 1}
		return g, nil
	}
	d, err := NewDyadic(1, x.Exponent())
	if err != nil {
		return Thermograph{}, err
	}
	lo, err := x.TrySub(d)
	if err != nil {
		return Thermograph{}, err
	}
	l, err := ThermographOfNumber(lo)
	if err != nil {
		return Thermograph{}, err
	}
	hi, err := x.TryAdd(d)
	if err != nil {
		return Thermograph{}, err
	}
	r, err := ThermographOfNumber(hi)
	if err != nil {
		return Thermograph{}, err
	}
	return NewThermograph([]Thermograph{l}, []Thermograph{r})
}

func (c *thermoCalc) temperature(left, right []Thermograph, times []Dyadic) Dyadic {
	minusOne := DyadicFromInt(-1)
	if c.scaffold(left, true, minusOne).Cmp(c.scaffold(right, false, minusOne)) < 0 {
		c.fail("the form hides a number")
		return Dyadic{}
	}
	diff := func(t Dyadic) Dyadic { return c.sub(c.scaffold(left, true, t), c.scaffold(right, false, t)) }
	prev, dprev := minusOne, diff(minusOne)
	temp, found := minusOne, dprev.Cmp(Dyadic{}) <= 0
	for _, t := range times[1:] {
		d := diff(t)
		if !found && d.Cmp(Dyadic{}) <= 0 {
			step := dprev
			if c.sub(dprev, d) != c.sub(t, prev) {
				step = c.half(dprev)
			}
			temp, found = c.add(prev, step), true
		}
		prev, dprev = t, d
	}
	if !found {
		temp = c.add(prev, c.half(dprev))
	}
	return temp
}

// NewThermograph constructs LS(t)=max(RW(left)(t)-t), RS(t)=min(LW(right)(t)+t)
// and their first meeting T >= -1, in game-value units. Errors:
// *InvalidInputError for empty "left", then "right"; *NoValueError for hidden
// numbers, arithmetic overflow, more than 1024 times or more than 32 wall points.
func NewThermograph(left, right []Thermograph) (Thermograph, error) {
	for i, opts := range [2][]Thermograph{left, right} {
		if len(opts) == 0 {
			return Thermograph{}, &InvalidInputError{Name: [2]string{"left", "right"}[i], Reason: "no option"}
		}
	}
	c := thermoCalc{}
	times := c.times(left, right)
	if c.err != nil {
		return Thermograph{}, c.err
	}
	temp := c.temperature(left, right, times)
	if c.err != nil {
		return Thermograph{}, c.err
	}
	g := Thermograph{
		mast: c.scaffold(left, true, temp), temp: temp,
		left: &[32][2]Dyadic{}, right: &[32][2]Dyadic{},
	}
	for _, t := range times {
		if t.Cmp(temp) < 0 {
			c.point(g.left, &g.nl, t, c.scaffold(left, true, t))
			c.point(g.right, &g.nr, t, c.scaffold(right, false, t))
		}
	}
	c.point(g.left, &g.nl, temp, g.mast)
	c.point(g.right, &g.nr, temp, g.mast)
	if c.err != nil {
		return Thermograph{}, c.err
	}
	return g, nil
}
