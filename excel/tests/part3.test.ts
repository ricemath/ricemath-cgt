import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cgt.js";
import { cell, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Cell = number | string | boolean;
const bindings: Record<string, (...args: never[]) => Cell | Cell[][]> = functions;
const names =
  "lasker_nim_is_p_position octal_grundy octal_period hex_grundy subtraction_grundy subtraction_period birthday simplest_between sign_expansion from_sign_expansion canonical_options thermograph_of_number thermograph wythoff_pair is_wythoff_p_position wythoff_winning_move".split(
    " ",
  );
await test("Given part 3, when exports are inspected, then all sixteen functions exist", (): void => {
  for (const name of names) assert.equal(typeof bindings[name], "function", name);
});
const path = process.env.RICEMATH_CGT_WASM;
assert.ok(path);
const module = await load(await readFile(path));
setEngine(module);
function flatten(value: unknown): Cell[] {
  if (typeof value === "bigint") return [cell(value)];
  if (value === null) return [0, 0];
  if (typeof value === "object") return Object.values(value).flatMap(flatten);
  assert.ok(typeof value === "number" || typeof value === "boolean");
  return [value];
}
await test("Given two valid inputs per function, when called, then every wrapper field is exact", (): void => {
  for (const n of [0, 3]) {
    const x = { numerator: n - 1, exponent: 1 };
    const range = [[n - 1, 1]];
    const cases: [string, unknown[], unknown][] = [
      ["lasker_nim_is_p_position", [[[n], [n]]], module.f64.laskerNimIsPPosition([n, n])],
      ["octal_grundy", ["0.3", n], module.f64.octalGrundy(n, "0.3")],
      ["hex_grundy", ["0.f", n], module.f64.hexGrundy(n, "0.f")],
      ["subtraction_grundy", [[[1], [3]], n], module.f64.subtractionGrundy(n, [1, 3])],
      ["subtraction_period", [[[1, n + 2]]], module.f64.subtractionPeriod([1, n + 2])],
      ["birthday", [range], module.f64.birthday(x)],
      ["simplest_between", [[], range], module.f64.simplestBetween(null, x)],
      ["sign_expansion", [range, 8], module.f64.signExpansion(x, 8)],
      [
        "from_sign_expansion",
        [n ? [[1], [-1, 1]] : []],
        module.f64.fromSignExpansion(n ? [1, -1, 1] : []),
      ],
      ["thermograph_of_number", [range], module.f64.thermographOfNumber(x)],
      [
        "thermograph",
        [[[n + 1, 0]], [[n - 1, 0]]],
        module.f64.thermograph({
          left: [{ number: { numerator: n + 1, exponent: 0 } }],
          right: [{ number: { numerator: n - 1, exponent: 0 } }],
        }),
      ],
      ["wythoff_pair", [n], module.f64.wythoffPair(n)],
      ["is_wythoff_p_position", [n, n + 1], module.f64.isWythoffPPosition(n, n + 1)],
      ["wythoff_winning_move", [n, n + 1], module.f64.wythoffWinningMove(n, n + 1)],
    ];
    const period = module.f64.octalPeriod(n, "0.3");
    cases.push([
      "octal_period",
      ["0.3", n],
      [period.found, period.start, period.period, ...period.values],
    ]);
    const options = module.f64.canonicalOptions(x);
    cases.push([
      "canonical_options",
      [range],
      [
        options.left !== null,
        options.right !== null,
        ...flatten(options.left),
        ...flatten(options.right),
      ],
    ]);
    for (const [name, args, value] of cases) {
      let expected: Cell | Cell[][];
      if (typeof value === "bigint") expected = cell(value);
      else if (typeof value === "boolean") expected = value;
      else if (name.endsWith("grundy") || name === "sign_expansion")
        expected = flatten(value).map((v) => [v]);
      else if (name.startsWith("thermograph")) {
        const graph = value as ReturnType<typeof module.f64.thermograph>;
        expected = [
          [
            ...flatten(graph.mast),
            ...flatten(graph.temperature),
            graph.left_wall.length,
            graph.right_wall.length,
            ...flatten(graph.left_wall),
            ...flatten(graph.right_wall),
          ],
        ];
      } else expected = [flatten(value)];
      const fn = bindings[name];
      assert.ok(fn, name);
      assert.deepEqual(fn(...(args as never[])), expected, name);
    }
  }
});
await test("Given invalid module inputs, when called, then Excel errors identify the input", (): void => {
  const cases: [string, unknown[], string][] = [
    ["lasker_nim_is_p_position", [[[NaN]]], "heaps"],
    ["octal_grundy", ["0.0", 4], "code"],
    ["subtraction_period", [[[0]]], "set"],
    ["simplest_between", [[[1, 0]], [[0, 0]]], "hi"],
    ["thermograph", [[], []], "left"],
    ["wythoff_pair", [-1], "k"],
    ["sign_expansion", [[[3, 0]], 1], "out"],
    ["from_sign_expansion", [[[0]]], "signs"],
    ["birthday", [[[0.5, 0]]], "x"],
    ["birthday", [[[1, 63]]], "x"],
  ];
  for (const [name, args, input] of cases) {
    const fn = bindings[name];
    assert.ok(fn, name);
    assert.throws(() => fn(...(args as never[])), new RegExp(`#NUM!.*${input}`));
  }
});
