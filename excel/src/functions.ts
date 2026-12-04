import { call, cell, engine, integer } from "./engine.ts";

/**
 * Evaluate a Blue-Red Hackenbush string from the ground upward.
 * @customfunction BLUE_RED_STRING_VALUE
 * @param blue Edge flags, row by row: 1 blue, 0 red; empty gives zero.
 * @returns One row: numerator (integer or digit text), exponent (0..62); value is numerator / 2^exponent.
 */
export function blue_red_string_value(blue: number[][]): (number | string)[][] {
  return call(() => {
    const value = engine().f64.blueRedStringValue(
      blue.flat().map((edge) => integer(edge, "blue", 1) === 1),
    );
    return [[cell(value.numerator), value.exponent]];
  }, "blue");
}

/**
 * Evaluate a rooted Green Hackenbush tree by the colon principle.
 * @customfunction GREEN_TREE_VALUE
 * @param parent Parent vertex indices, row by row, at most 256 edges; entry i-1 is in 0..i-1.
 * @returns Nimber (unsigned 64-bit integer); integers above 2^53-1 are digit text.
 */
export function green_tree_value(parent: number[][]): number | string {
  return call(
    () => cell(engine().f64.greenTreeValue(parent.flat().map((p) => integer(p, "parent", 256)))),
    "parent",
  );
}

/**
 * Evaluate a Green Hackenbush graph by fusion.
 * @customfunction GREEN_GRAPH_VALUE
 * @param edges At most 256 rows of two vertex indices in 0..256; vertex 0 is ground.
 * @returns Nimber (unsigned 64-bit integer); integers above 2^53-1 are digit text.
 */
export function green_graph_value(edges: number[][]): number | string {
  return call(() => {
    const pairs = edges.map((row): [number, number] => {
      integer(row.length, "edges", 2);
      return [integer(row[0] ?? NaN, "edges", 256), integer(row[1] ?? NaN, "edges", 256)];
    });
    return cell(engine().f64.greenGraphValue(pairs));
  }, "edges");
}

/**
 * Multiply two nimbers in the field below 2^64.
 * @customfunction NIM_PRODUCT
 * @param a Nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @param b Nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @returns Nimber (unsigned 64-bit integer); integers above 2^53-1 are digit text.
 */
export function nim_product(a: number, b: number): number | string {
  return call(() => cell(engine().f64.nimProduct(integer(a, "a"), integer(b, "b"))), "a, b");
}
