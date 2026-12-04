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

/**
 * Square a nimber below 2^64.
 * @customfunction NIM_SQUARE
 * @param a Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @returns Nimber below 2^64; integers above 2^53-1 are digit text.
 */
export function nim_square(a: number): number | string {
  return call(() => cell(engine().f64.nimSquare(integer(a, "a"))));
}

/**
 * Raise a nimber to an integer power; zero to power zero is one.
 * @customfunction NIM_POWER
 * @param a Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @param e Dimensionless exponent, whole number in 0..2^53-1 (exact worksheet input).
 * @returns Nimber below 2^64; integers above 2^53-1 are digit text.
 */
export function nim_power(a: number, e: number): number | string {
  return call(() => cell(engine().f64.nimPower(integer(a, "a"), integer(e, "e"))));
}

/**
 * Invert a nonzero nimber below 2^64.
 * @customfunction NIM_INVERSE
 * @param a Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input).
 * @returns Nimber below 2^64; integers above 2^53-1 are digit text.
 */
export function nim_inverse(a: number): number | string {
  return call(() => cell(engine().f64.nimInverse(integer(a, "a"))));
}

/**
 * Find the unique nim square root below 2^64.
 * @customfunction NIM_SQRT
 * @param a Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @returns Nimber below 2^64; integers above 2^53-1 are digit text.
 */
export function nim_sqrt(a: number): number | string {
  return call(() => cell(engine().f64.nimSqrt(integer(a, "a"))));
}

/**
 * Compute the absolute trace from the 64-bit nimber field.
 * @customfunction NIM_TRACE
 * @param a Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @returns Dimensionless integer, 0 or 1; integers above 2^53-1 are digit text.
 */
export function nim_trace(a: number): number | string {
  return call(() => cell(engine().f64.nimTrace(integer(a, "a"))));
}

/**
 * Find the multiplicative order of a nonzero nimber.
 * @customfunction NIM_ORDER
 * @param a Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input).
 * @returns Dimensionless integer dividing 2^64-1; integers above 2^53-1 are digit text.
 */
export function nim_order(a: number): number | string {
  return call(() => cell(engine().f64.nimOrder(integer(a, "a"))));
}

/**
 * Find the smallest exponent giving the target in the base subgroup.
 * @customfunction NIM_DISCRETE_LOG
 * @param base Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input).
 * @param a Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input).
 * @returns Dimensionless nonnegative exponent; integers above 2^53-1 are digit text.
 */
export function nim_discrete_log(base: number, a: number): number | string {
  return call(() => cell(engine().f64.nimDiscreteLog(integer(base, "base"), integer(a, "a"))));
}

/**
 * Test whether a nimber generates all nonzero 64-bit nimbers.
 * @customfunction NIM_IS_PRIMITIVE
 * @param a Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @returns TRUE for a generator, otherwise FALSE.
 */
export function nim_is_primitive(a: number): boolean {
  return call(() => engine().f64.nimIsPrimitive(integer(a, "a")));
}

/**
 * Multiply two nimbers in the field below 2^128.
 * @customfunction NIM_PRODUCT_128
 * @param a Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @param b Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @returns Nimber below 2^128; integers above 2^53-1 are digit text.
 */
export function nim_product_128(a: number, b: number): number | string {
  return call(() => cell(engine().f64.nimProduct128(integer(a, "a"), integer(b, "b"))));
}

/**
 * Square a nimber in the field below 2^128.
 * @customfunction NIM_SQUARE_128
 * @param a Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @returns Nimber below 2^128; integers above 2^53-1 are digit text.
 */
export function nim_square_128(a: number): number | string {
  return call(() => cell(engine().f64.nimSquare128(integer(a, "a"))));
}

/**
 * Raise a 128-bit nimber to an integer power; zero to power zero is one.
 * @customfunction NIM_POWER_128
 * @param a Dimensionless nimber, whole number in 0..2^53-1 (exact worksheet input).
 * @param e Dimensionless exponent, whole number in 0..2^53-1 (exact worksheet input).
 * @returns Nimber below 2^128; integers above 2^53-1 are digit text.
 */
export function nim_power_128(a: number, e: number): number | string {
  return call(() => cell(engine().f64.nimPower128(integer(a, "a"), integer(e, "e"))));
}

/**
 * Invert a nonzero nimber in the field below 2^128.
 * @customfunction NIM_INVERSE_128
 * @param a Dimensionless nimber, whole number in 1..2^53-1 (exact worksheet input).
 * @returns Nimber below 2^128; integers above 2^53-1 are digit text.
 */
export function nim_inverse_128(a: number): number | string {
  return call(() => cell(engine().f64.nimInverse128(integer(a, "a"))));
}

/**
 * Find the Grundy nimber of one Lasker nim heap.
 * @customfunction LASKER_NIM_GRUNDY
 * @param n Token count, whole number in 0..2^53-1 (exact worksheet input).
 * @returns Grundy nimber below 2^64; integers above 2^53-1 are digit text.
 */
export function lasker_nim_grundy(n: number): number | string {
  return call(() => cell(engine().f64.laskerNimGrundy(integer(n, "n"))));
}

/**
 * Find the first winning heap reduction in normal nim.
 * @customfunction NIM_WINNING_MOVE
 * @param heaps Token counts, row by row, whole numbers in 0..2^53-1; empty allowed.
 * @returns One row: found (TRUE/FALSE), zero-based heap index, new token count (number or digit text).
 */
export function nim_winning_move(heaps: number[][]): (number | string | boolean)[][] {
  return call(() => {
    const value = engine().f64.nimWinningMove(heaps.flat().map((value) => integer(value, "heaps")));
    return [[value.found, value.heap, cell(value.size)]];
  });
}

/**
 * Test whether the player to move loses in last-token-loses nim.
 * @customfunction MISERE_NIM_IS_P_POSITION
 * @param heaps Token counts, row by row, whole numbers in 0..2^53-1; empty allowed.
 * @returns TRUE for a losing position, otherwise FALSE.
 */
export function misere_nim_is_p_position(heaps: number[][]): boolean {
  return call(() => {
    return engine().f64.misereNimIsPPosition(heaps.flat().map((value) => integer(value, "heaps")));
  });
}

/**
 * Test whether the player to move loses in Moore's Nim_k.
 * @customfunction MOORE_NIM_IS_P_POSITION
 * @param heaps Token counts, row by row, whole numbers in 0..2^53-1; empty allowed.
 * @param k Maximum heaps changed per move, whole number in 1..2^32-1.
 * @returns TRUE for a losing position, otherwise FALSE.
 */
export function moore_nim_is_p_position(heaps: number[][], k: number): boolean {
  return call(() => {
    return engine().f64.mooreNimIsPPosition(
      integer(k, "k", 0xffffffff),
      heaps.flat().map((value) => integer(value, "heaps")),
    );
  });
}

/**
 * Find a winning move sending coins from a step to the step below.
 * @customfunction STAIRCASE_NIM_WINNING_MOVE
 * @param coins Token counts, row by row, whole numbers in 0..2^53-1; empty allowed.
 * @returns One row: found (TRUE/FALSE), zero-based step index (index 0 is step 1), coins moved (number or digit text).
 */
export function staircase_nim_winning_move(coins: number[][]): (number | string | boolean)[][] {
  return call(() => {
    const value = engine().f64.staircaseNimWinningMove(
      coins.flat().map((value) => integer(value, "coins")),
    );
    return [[value.found, value.step, cell(value.coins)]];
  });
}
