package cgt

const (
	hackenbushMaxEdges = 256
	hackenbushVertices = hackenbushMaxEdges + 1
)

func edgeSign(blue bool) int64 {
	if blue {
		return 1
	}
	return -1
}

// BlueRedStringValue returns the exact value of a ground-up Blue-Red string.
// Formula: s*r + sum(s_i / 2^(i+1-r)), where r is the first colour run's
// length, s and s_i are +1 for blue and -1 for red, and i starts at zero.
// Unit: a dyadic game value; an empty string is zero.
// Errors: *NoValueError if an intermediate result or value does not fit Dyadic
// (an int64 numerator and a reduced denominator exponent at most 62).
func BlueRedStringValue(blue []bool) (Dyadic, error) {
	if len(blue) == 0 {
		return Dyadic{}, nil
	}
	run := 1
	for run < len(blue) && blue[run] == blue[0] {
		run++
	}
	value := DyadicFromInt(edgeSign(blue[0]) * int64(run))
	for i := run; i < len(blue); i++ {
		exp := i + 1 - run
		if exp < 1 || exp > MaxDyadicExp {
			return Dyadic{}, dyadicOverflow()
		}
		term, err := NewDyadic(edgeSign(blue[i]), uint32(exp))
		if err != nil {
			return Dyadic{}, dyadicOverflow()
		}
		value, err = value.TryAdd(term)
		if err != nil {
			return Dyadic{}, err
		}
	}
	return value, nil
}

func checkParents(parent []uint32) error {
	if len(parent) > hackenbushMaxEdges {
		return &InvalidInputError{Name: "parent", Reason: "a green Hackenbush tree has at most 256 edges"}
	}
	for idx, p := range parent {
		if p >= uint32(idx+1) {
			return &InvalidInputError{Name: "parent", Reason: "a parent index is at or above its vertex"}
		}
	}
	return nil
}

// GreenTreeValue returns the nimber of a rooted Green tree by the colon principle.
// Formula: v(vertex) = XOR_children(v(child)+1), ordinary addition before XOR.
// Unit: a uint64 nimber. Vertex 0 is ground; parent[i-1] is below vertex i.
// An empty tree is zero. Values use a fixed array of 257 vertices.
// Errors: *InvalidInputError named parent for more than 256 edges or a parent
// at or above its vertex, checked in that order; *NoValueError on overflow.
func GreenTreeValue(parent []uint32) (uint64, error) {
	if err := checkParents(parent); err != nil {
		return 0, err
	}
	var values [hackenbushVertices]uint64
	for vertex := len(parent); vertex > 0; vertex-- {
		if values[vertex] == ^uint64(0) {
			return 0, dyadicOverflow()
		}
		values[parent[vertex-1]] ^= values[vertex] + 1
	}
	return values[0], nil
}

type graphVertex struct{ time, low, parent, incoming, next int }

// nextGraphEdge skips only the incoming edge, preserving parallel back edges.
func nextGraphEdge(edges [][2]uint32, current int, node graphVertex) (int, int, bool) {
	for i := node.next; i < len(edges); i++ {
		if i == node.incoming {
			continue
		}
		e := edges[i]
		if int(e[0]) == current {
			return i, int(e[1]), true
		}
		if int(e[1]) == current {
			return i, int(e[0]), true
		}
	}
	return 0, 0, false
}

// graphBridges walks from ground iteratively in edge order, recording low links.
func graphBridges(edges [][2]uint32) ([hackenbushVertices]graphVertex, [hackenbushMaxEdges]bool) {
	var nodes [hackenbushVertices]graphVertex
	var bridges [hackenbushMaxEdges]bool
	nodes[0] = graphVertex{time: 1, low: 1, incoming: hackenbushMaxEdges}
	current, clock := 0, 1
	for {
		node := nodes[current]
		edge, other, found := nextGraphEdge(edges, current, node)
		if found {
			nodes[current].next = edge + 1
			target := nodes[other]
			if target.time == 0 {
				clock++
				nodes[other] = graphVertex{time: clock, low: clock, parent: current, incoming: edge}
				current = other
			} else {
				nodes[current].low = min(node.low, target.time)
			}
		} else {
			if current == 0 {
				break
			}
			parent := &nodes[node.parent]
			bridges[node.incoming] = node.low > parent.time
			parent.low = min(parent.low, node.low)
			current = node.parent
		}
	}
	return nodes, bridges
}

func graphClass(classes *[hackenbushVertices]int, vertex int) int {
	for classes[vertex] != vertex {
		vertex = classes[vertex]
	}
	return vertex
}

// GreenGraphValue returns a Green Hackenbush graph's nimber by fusion.
// Formula: fuse non-bridge endpoints, then evaluate each class as
// (loops mod 2) XOR XOR_children(value+1), using ordinary addition before XOR.
// Unit: a uint64 nimber. Edges are undirected endpoint pairs; label 0 is ground.
// Loops and parallel edges are allowed. Floating parts contribute zero.
// Errors: *InvalidInputError named edges for more than 256 edges or labels
// above 256, including floating parts; *NoValueError on overflow.
func GreenGraphValue(edges [][2]uint32) (uint64, error) {
	if len(edges) > hackenbushMaxEdges {
		return 0, badGraphEdges()
	}
	for _, e := range edges {
		if e[0] > hackenbushMaxEdges || e[1] > hackenbushMaxEdges {
			return 0, badGraphEdges()
		}
	}
	nodes, bridges := graphBridges(edges)
	var classes [hackenbushVertices]int
	for i := range classes {
		classes[i] = i
	}
	for i, e := range edges {
		if !bridges[i] && nodes[e[0]].time != 0 {
			a, b := graphClass(&classes, int(e[0])), graphClass(&classes, int(e[1]))
			classes[a] = b
		}
	}
	var values [hackenbushVertices]uint64
	for i, e := range edges {
		if !bridges[i] && nodes[e[0]].time != 0 {
			values[graphClass(&classes, int(e[0]))] ^= 1
		}
	}
	for time := hackenbushVertices; time >= 2; time-- {
		for vertex, node := range nodes {
			if node.time != time || !bridges[node.incoming] {
				continue
			}
			child, parent := graphClass(&classes, vertex), graphClass(&classes, node.parent)
			if values[child] == ^uint64(0) {
				return 0, dyadicOverflow()
			}
			values[parent] ^= values[child] + 1
			break
		}
	}
	return values[graphClass(&classes, 0)], nil
}

func badGraphEdges() error {
	return &InvalidInputError{Name: "edges", Reason: "at most 256 edges with vertex labels at most 256"}
}
