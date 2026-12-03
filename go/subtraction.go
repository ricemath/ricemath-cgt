package cgt

func subtractionWidth(set []uint32) (int, error) {
	previous := uint32(0)
	for _, s := range set {
		if s <= previous || s > 64 {
			return 0, &InvalidInputError{Name: "set", Reason: "must be strictly increasing with entries in 1..=64"}
		}
		previous = s
	}
	if previous == 0 {
		return 0, &InvalidInputError{Name: "set", Reason: "must not be empty"}
	}
	return int(previous), nil
}

func subtractionMex(options [65]bool) uint32 {
	for g, present := range options {
		if !present {
			return uint32(g)
		}
	}
	return 65
}

// SubtractionGrundy fills out[n] = mex{G(n-s): s in set, s <= n}.
// Unit: nimbers for heaps of n tokens. An empty output is valid.
// Errors: *InvalidInputError named "set" for an empty set or entries that
// are not strictly increasing in 1..64. Validation precedes all writes.
func SubtractionGrundy(set, out []uint32) error {
	if _, err := subtractionWidth(set); err != nil {
		return err
	}
	for n := range out {
		var options [65]bool
		for _, s := range set {
			if uint64(s) > uint64(n) {
				break
			}
			options[out[n-int(s)]] = true
		}
		out[n] = subtractionMex(options)
	}
	return nil
}

func subtractionAdvance(set []uint32, window *[64]uint8, w int, steps *int) error {
	*steps++
	if *steps > 1<<24 {
		return &NoValueError{Reason: "subtraction cycle search exceeded 2^24 steps"}
	}
	var options [65]bool
	for _, s := range set {
		options[window[w-int(s)]] = true
	}
	next := subtractionMex(options)
	if next > 64 {
		return dyadicOverflow()
	}
	copy(window[:w-1], window[1:w])
	window[w-1] = uint8(next)
	return nil
}

// SubtractionPeriod returns the least positive period lambda, then the least
// preperiod mu, with G(n+lambda) = G(n) for all n >= mu. Unit: heap-size steps.
// Errors: *InvalidInputError named "set" for an empty set or entries not
// strictly increasing in 1..64; *NoValueError after 2^24 window transitions.
// Brent's cycle search uses fixed windows of width max(set).
func SubtractionPeriod(set []uint32) (preperiod, periodLength int, failure error) {
	w, err := subtractionWidth(set)
	if err != nil {
		return 0, 0, err
	}
	var values [64]uint32
	if err := SubtractionGrundy(set, values[:w]); err != nil {
		return 0, 0, err
	}
	var initial [64]uint8
	for i, g := range values[:w] {
		if g > 64 {
			return 0, 0, dyadicOverflow()
		}
		initial[i] = uint8(g)
	}
	tortoise, hare := initial, initial
	steps := 0
	if err := subtractionAdvance(set, &hare, w, &steps); err != nil {
		return 0, 0, err
	}
	power, period := 1, 1
	for tortoise != hare {
		if power == period {
			tortoise = hare
			power *= 2
			period = 0
		}
		if err := subtractionAdvance(set, &hare, w, &steps); err != nil {
			return 0, 0, err
		}
		period++
	}
	tortoise, hare = initial, initial
	for range period {
		if err := subtractionAdvance(set, &hare, w, &steps); err != nil {
			return 0, 0, err
		}
	}
	start := 0
	for tortoise != hare {
		if err := subtractionAdvance(set, &tortoise, w, &steps); err != nil {
			return 0, 0, err
		}
		if err := subtractionAdvance(set, &hare, w, &steps); err != nil {
			return 0, 0, err
		}
		start++
	}
	return start, period, nil
}
