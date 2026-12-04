import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { CgtError, load, STATUS } from "../../wasm/js/cgt.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  blue_red_string_value,
  green_tree_value,
  green_graph_value,
  nim_product,
} from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws(engine, /engine.*not set/i);
});
const path = process.env.RICEMATH_CGT_WASM;
assert.ok(path, "RICEMATH_CGT_WASM must name the wasm module");
const module = await load(await readFile(path));
setEngine(module);
const integer = (value: bigint): number | string =>
  value > BigInt(Number.MAX_SAFE_INTEGER) || value < BigInt(Number.MIN_SAFE_INTEGER)
    ? value.toString()
    : Number(value);

await test("four custom functions preserve every wrapper result field", (): void => {
  for (const blue of [[], [true], [true, false, true], [false, false]]) {
    const value = module.f64.blueRedStringValue(blue);
    assert.deepEqual(blue_red_string_value([blue.map(Number)]), [
      [integer(value.numerator), value.exponent],
    ]);
  }
  for (const parent of [[], [0], [0, 1, 2], [0, 0, 1]]) {
    assert.equal(green_tree_value([parent]), integer(module.f64.greenTreeValue(parent)));
  }
  for (const edges of [
    [],
    [[0, 1]],
    [
      [0, 1],
      [1, 2],
      [2, 0],
    ],
  ] as [number, number][][]) {
    assert.equal(green_graph_value(edges), integer(module.f64.greenGraphValue(edges)));
  }
  for (const a of [0, 1, 3, Number.MAX_SAFE_INTEGER]) {
    for (const b of [0, 1, 7, Number.MAX_SAFE_INTEGER]) {
      assert.equal(nim_product(a, b), integer(module.f64.nimProduct(a, b)));
    }
  }
});

await test("ranges flatten row by row and invalid inputs name the argument", (): void => {
  assert.equal(green_tree_value([[0, 1], [2]]), integer(module.f64.greenTreeValue([0, 1, 2])));
  const cases: [string, () => unknown][] = [
    ["parent", (): unknown => green_tree_value([[1]])],
    ["parent", (): unknown => green_tree_value([[NaN]])],
    ["edges", (): unknown => green_graph_value([[0]])],
    ["edges", (): unknown => green_graph_value([[0, 257]])],
    ["blue", (): unknown => blue_red_string_value([[2]])],
    ["a", (): unknown => nim_product(Infinity, 1)],
    ["b", (): unknown => nim_product(1, 0.5)],
    ["a", (): unknown => nim_product(Number.MAX_SAFE_INTEGER + 1, 1)],
  ];
  for (const [input, fn] of cases) assert.throws(fn, new RegExp(`#NUM!.*${input}`));
});

await test("error factory maps core kinds and lets other exceptions pass", (): void => {
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.PANIC, STATUS.BAD_CALL]) {
    const error = new CgtError(status, "test", "parent", "reason");
    const code =
      status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): unknown =>
        call((): never => {
          throw error;
        }),
      new RegExp(`${code}.*parent`),
    );
  }
  const other = new Error("unrelated");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw other;
      }),
    (error: unknown): boolean => error === other,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
});
