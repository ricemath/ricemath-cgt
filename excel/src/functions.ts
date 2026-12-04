import type { DyadicInput, Thermograph } from "../../wasm/js/cgt.js";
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

type Cells = (number | string | boolean)[][];
function count(value: number): number {
  return integer(value, "out", 16777216);
}
function signed(value: number, name: string, max = Number.MAX_SAFE_INTEGER): number {
  integer(Math.abs(value), name, max);
  return value;
}
function dyadic(row: number[], name: string): DyadicInput {
  integer(row.length - 2, name, 0);
  const numerator = row[0] ?? NaN;
  signed(numerator, name);
  return { numerator, exponent: integer(row[1] ?? NaN, name, 62) };
}
function input(value: number[][], name: string): DyadicInput {
  return dyadic(value.flat(), name);
}
function pair(value: DyadicInput): (number | string)[] {
  return [cell(BigInt(value.numerator)), value.exponent];
}
function graphRow(value: Thermograph): Cells {
  const { mast, temperature, left_wall: left, right_wall: right } = value;
  const points = [...left, ...right].flatMap((p) => p.flatMap(pair));
  return [[...pair(mast), ...pair(temperature), left.length, right.length, ...points]];
}
/**
 * Test whether the player to move loses in Lasker nim.
 * @customfunction LASKER_NIM_IS_P_POSITION
 * @param heaps Token counts, row by row, whole numbers in 0..2^53-1; empty allowed.
 * @returns TRUE for a losing position, otherwise FALSE.
 */
export function lasker_nim_is_p_position(heaps: number[][]): boolean {
  return call(() =>
    engine().f64.laskerNimIsPPosition(heaps.flat().map((v) => integer(v, "heaps"))),
  );
}
/**
 * Tabulate octal-game Grundy values starting at the empty heap.
 * @customfunction OCTAL_GRUNDY
 * @param code Text 0. followed by 1..32 octal digits, ending nonzero.
 * @param out Number of heap sizes, whole number in 0..16777216.
 * @returns Column of dimensionless Grundy nimbers.
 */
export function octal_grundy(code: string, out: number): number[][] {
  return call(() =>
    engine()
      .f64.octalGrundy(count(out), code)
      .map((v) => [v]),
  );
}
/**
 * Tabulate octal values and seek the smallest certified period.
 * @customfunction OCTAL_PERIOD
 * @param code Text 0. followed by 1..32 octal digits, ending nonzero.
 * @param out Number of heap sizes, whole number in 0..16777216.
 * @returns One row: found, start, period (heap steps), then Grundy values from heap zero.
 */
export function octal_period(code: string, out: number): Cells {
  return call(() => {
    const v = engine().f64.octalPeriod(count(out), code);
    return [[v.found, v.start, v.period, ...v.values]];
  });
}
/**
 * Tabulate hexadecimal-game Grundy values starting at the empty heap.
 * @customfunction HEX_GRUNDY
 * @param code Text d0. followed by 1..32 lowercase hex digits; d0 is 0, 4, 8 or c; ending nonzero, or a single 0 when d0 is nonzero.
 * @param out Number of heap sizes, whole number in 0..16777216.
 * @returns Column of dimensionless Grundy nimbers.
 */
export function hex_grundy(code: string, out: number): number[][] {
  return call(() =>
    engine()
      .f64.hexGrundy(count(out), code)
      .map((v) => [v]),
  );
}
/**
 * Tabulate subtraction-game Grundy values starting at the empty heap.
 * @customfunction SUBTRACTION_GRUNDY
 * @param set Removable token counts, row by row, nonempty, strictly increasing integers in 1..64.
 * @param out Number of heap sizes, whole number in 0..16777216.
 * @returns Column of dimensionless Grundy nimbers.
 */
export function subtraction_grundy(set: number[][], out: number): number[][] {
  return call(() =>
    engine()
      .f64.subtractionGrundy(
        count(out),
        set.flat().map((v) => integer(v, "set", 64)),
      )
      .map((v) => [v]),
  );
}
/**
 * Find the exact smallest period and preperiod of a subtraction game.
 * @customfunction SUBTRACTION_PERIOD
 * @param set Removable token counts, row by row, nonempty, strictly increasing integers in 1..64.
 * @returns One row: start, period, both in heap-size steps.
 */
export function subtraction_period(set: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.subtractionPeriod(set.flat().map((n) => integer(n, "set", 64)));
    return [[v.start, v.period]];
  });
}
/**
 * Count the construction days of a finite surreal number.
 * @customfunction BIRTHDAY
 * @param x Two cells: signed whole numerator in -(2^53-1)..2^53-1, exponent in 0..62; value numerator/2^exponent.
 * @returns Days (sign count), as an integer or digit text above 2^53-1.
 */
export function birthday(x: number[][]): number | string {
  return call(() => cell(engine().f64.birthday(input(x, "x"))));
}
/**
 * Find the simplest finite surreal strictly between two bounds.
 * @customfunction SIMPLEST_BETWEEN
 * @param lo Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; empty means no bound.
 * @param hi Two cells in the same units and range as lo; empty means no bound; otherwise hi must exceed lo.
 * @returns One row: numerator (integer or digit text), exponent; value numerator/2^exponent.
 */
export function simplest_between(lo: number[][], hi: number[][]): Cells {
  return call(() => {
    const lower = lo.flat().length ? input(lo, "lo") : null;
    const upper = hi.flat().length ? input(hi, "hi") : null;
    return [pair(engine().f64.simplestBetween(lower, upper))];
  });
}
/**
 * Write the sign path of a finite surreal number.
 * @customfunction SIGN_EXPANSION
 * @param x Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent.
 * @param out Sign capacity, whole number in 0..16777216, at least the birthday.
 * @returns Column of dimensionless signs, each -1 or +1.
 */
export function sign_expansion(x: number[][], out: number): number[][] {
  return call(() =>
    engine()
      .f64.signExpansion(input(x, "x"), count(out))
      .map((v) => [v]),
  );
}
/**
 * Reconstruct a finite surreal from its sign path.
 * @customfunction FROM_SIGN_EXPANSION
 * @param signs Dimensionless signs -1 or +1, row by row; empty gives zero.
 * @returns One row: numerator (integer or digit text), exponent; value numerator/2^exponent.
 */
export function from_sign_expansion(signs: number[][]): Cells {
  return call(() => [
    pair(engine().f64.fromSignExpansion(signs.flat().map((v) => signed(v, "signs", 1)))),
  ]);
}
/**
 * Find the canonical left and right options of a finite surreal.
 * @customfunction CANONICAL_OPTIONS
 * @param x Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent.
 * @returns One row: has_left, has_right, left numerator, left exponent, right numerator, right exponent; absent options use 0,0.
 */
export function canonical_options(x: number[][]): Cells {
  return call(() => {
    const v = engine().f64.canonicalOptions(input(x, "x"));
    const zero = { numerator: 0, exponent: 0 };
    return [[v.left !== null, v.right !== null, ...pair(v.left ?? zero), ...pair(v.right ?? zero)]];
  });
}
/**
 * Construct the exact thermograph of a finite surreal number.
 * @customfunction THERMOGRAPH_OF_NUMBER
 * @param x Two cells: signed whole numerator within 2^53-1 in magnitude, exponent 0..62; value numerator/2^exponent.
 * @returns One row: mast numerator/exponent, temperature numerator/exponent, left/right point counts, then left/right points (time numerator/exponent, value numerator/exponent); game-value units.
 */
export function thermograph_of_number(x: number[][]): Cells {
  return call(() => graphRow(engine().f64.thermographOfNumber(input(x, "x"))));
}
/**
 * Construct a scaffold thermograph from numeric left and right options.
 * @customfunction THERMOGRAPH
 * @param left Nonempty rows of signed whole numerators within 2^53-1 in magnitude and exponents 0..62; game values numerator/2^exponent.
 * @param right Nonempty rows in the same units and range as left; scaffolds must meet for temperature at least -1.
 * @returns One row: mast numerator/exponent, temperature numerator/exponent, left/right point counts, then left/right points (time numerator/exponent, value numerator/exponent); game-value units.
 */
export function thermograph(left: number[][], right: number[][]): Cells {
  return call(() => {
    const options = (rows: number[][], name: string): { number: DyadicInput }[] =>
      rows.map((r) => ({ number: dyadic(r, name) }));
    return graphRow(
      engine().f64.thermograph({ left: options(left, "left"), right: options(right, "right") }),
    );
  });
}
/**
 * Find the kth Wythoff losing pair.
 * @customfunction WYTHOFF_PAIR
 * @param k Pair index, whole number in 0..2^53-1.
 * @returns One row: heap counts a, b (integers or digit text above 2^53-1).
 */
export function wythoff_pair(k: number): Cells {
  return call(() => {
    const v = engine().f64.wythoffPair(integer(k, "k"));
    return [[cell(v.a), cell(v.b)]];
  });
}
/**
 * Test whether two heaps form a losing Wythoff position.
 * @customfunction IS_WYTHOFF_P_POSITION
 * @param a Token count, whole number in 0..2^53-1.
 * @param b Token count, whole number in 0..2^53-1.
 * @returns TRUE for a losing position, otherwise FALSE.
 */
export function is_wythoff_p_position(a: number, b: number): boolean {
  return call(() => engine().f64.isWythoffPPosition(integer(a, "a"), integer(b, "b")));
}
/**
 * Find a winning Wythoff move retaining the most tokens.
 * @customfunction WYTHOFF_WINNING_MOVE
 * @param a Token count, whole number in 0..2^53-1.
 * @param b Token count, whole number in 0..2^53-1.
 * @returns One row: found (TRUE/FALSE), new heap counts a, b (integers or digit text above 2^53-1).
 */
export function wythoff_winning_move(a: number, b: number): Cells {
  return call(() => {
    const v = engine().f64.wythoffWinningMove(integer(a, "a"), integer(b, "b"));
    return [[v.found, cell(v.a), cell(v.b)]];
  });
}
