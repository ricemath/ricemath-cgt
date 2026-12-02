"""Generate Green graph fixtures with fusion and independent move-search routes."""
import argparse
import functools
import importlib.util
import itertools
import pathlib
import platform

Edges = tuple[tuple[int, int], ...]
spec = importlib.util.spec_from_file_location(
    "formulas", pathlib.Path(__file__).with_name("formulas.py"))
if spec is None or spec.loader is None:
    message = "cannot load formulas.py"
    raise SystemExit(message)
formulas = importlib.util.module_from_spec(spec)
spec.loader.exec_module(formulas)

def reachable(edges: Edges) -> set[int]:
    """Find the vertices reachable from ground, including isolated ground."""
    seen = {0}
    while True:
        more = {v for u, v in edges if u in seen} | {u for u, v in edges if v in seen}
        if more <= seen:
            return seen
        seen |= more
def fusion(edges: Edges) -> int:
    """Route O: classify bridges by deletion, fuse cycles, evaluate the class tree."""
    seen = reachable(edges)
    edges = tuple(e for e in edges if e[0] in seen)
    bridges = [not set(edge) <= reachable(edges[:i] + edges[i + 1:])
               for i, edge in enumerate(edges)]
    classes = list(range(257))
    for (u, v), bridge in zip(edges, bridges, strict=True):
        if not bridge:
            a, b = classes[u], classes[v]
            classes = [b if c == a else c for c in classes]
    loops, tree = [0] * 257, [[] for _ in range(257)]
    for (u, v), bridge in zip(edges, bridges, strict=True):
        a, b = classes[u], classes[v]
        if bridge:
            tree[a].append(b)
            tree[b].append(a)
        else:
            loops[a] ^= 1
    order = [(classes[0], -1)]
    for vertex, previous in order:
        order.extend((child, vertex) for child in tree[vertex] if child != previous)
    for vertex, previous in reversed(order[1:]):
        loops[previous] ^= loops[vertex] + 1
    return loops[classes[0]]
@functools.cache
def search(edges: Edges) -> int:
    """Route X: cut each edge, flood-fill from ground, then take mex of moves."""
    reached, pending = {0}, [0]
    while pending:
        vertex = pending.pop()
        for u, v in edges:
            other = v if u == vertex else u if v == vertex else None
            if other is not None and other not in reached:
                reached.add(other)
                pending.append(other)
    attached = tuple(e for e in edges if set(e) <= reached)
    if attached != edges:
        return search(attached)
    options = {search(edges[:cut] + edges[cut + 1:]) for cut in range(len(edges))}
    return formulas.mex(options)

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    cases = [("empty", [])]
    for n in range(1, 7):
        cycle = [(v, (v + 1) % n) for v in range(n)]
        cases.extend(((f"cycle{n}", cycle),
                      (f"stalk_cycle{n}", [(0, 1)] + [(u + 1, v + 1) for u, v in cycle])))
    cases.append(("k4", list(itertools.combinations(range(4), 2))))
    cases.extend((f"theta{n}", [(0, 1)] + [(0, v) for v in range(2, n + 3)] + [
        (v, 1) for v in range(2, n + 3)]) for n in range(1, 4))
    cases.extend((f"parallel{n}", [(0, 1)] * n) for n in range(1, 7))
    cases.extend((f"loops{n}", [(0, 1)] + [(1, 1)] * n) for n in range(1, 5))
    cases.extend((f"floating{n}", [(0, 1)] + [
        (v + 10, (v + 1) % n + 10) for v in range(n)]) for n in range(1, 4))
    cases.extend((f"tree{n}", [(v // 2, v + 1) for v in range(n * 3)]) for n in range(1, 5))
    seed = 20261201
    for n in range(8):
        vertices = []
        for _ in range(2 * (n + 4)):
            seed = (1664525 * seed + 1013904223) % (1 << 32)
            vertices.append((seed >> 16) % 6)
        cases.append((f"random{n}", list(zip(vertices[::2], vertices[1::2], strict=True))))
    cases.extend((("cycle256", [(v, (v + 1) % 256) for v in range(256)]),
                  ("edges257", [(0, 0)] * 257),
                  ("label257", [(257, 257)])))
    lines = [("# generator: tools/oracle/gen_green_graph.py 1.0; "
              f"python {platform.python_version()}; mpmath {formulas.mp.__version__}; "
              f"date {args.date}"),
             "# args: comma-separated u-v edges; empty for none; ground 0; labels 0..256",
             "# error: - or InvalidInput:edges; o: fusion; x: mex for <=14 edges, else -",
             "function\tcase\targs\terror\to\tx"]
    for name, edges in cases:
        invalid = len(edges) > 256 or any(max(e) > 256 for e in edges)
        o = "-" if invalid else str(fusion(tuple(edges)))
        x = "-" if invalid or len(edges) > 14 else str(search(tuple(edges)))
        if x not in ("-", o):
            message = f"route disagreement: {name}: {o} != {x}"
            raise ValueError(message)
        encoded = ",".join(f"{u}-{v}" for u, v in edges) or "empty"
        error = "InvalidInput:edges" if invalid else "-"
        lines.append(f"green_graph_value\t{name}\t{encoded}\t{error}\t{o}\t{x}")
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/green_graph.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
