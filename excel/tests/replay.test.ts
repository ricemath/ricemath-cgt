import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cgt.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, number, results, slots } from "./lib/fixtures.ts";

type Cell = number | string | boolean;
type Custom = (...args: never[]) => Cell | Cell[][];
const bindings: Record<string, Custom> = functions;
const required =
  "nim_square nim_power nim_inverse nim_sqrt nim_trace nim_order nim_discrete_log nim_is_primitive nim_product_128 nim_square_128 nim_power_128 nim_inverse_128 nim_winning_move misere_nim_is_p_position moore_nim_is_p_position staircase_nim_winning_move lasker_nim_grundy".split(
    " ",
  );

await test("slot parser handles absent results and preserves f64 bits", (): void => {
  assert.deepEqual(slots("-"), []);
  for (const value of [0, -0, 1, Infinity]) assert.equal(number(bits(value)), value);
  assert.throws(() => slots("not-hex"));
});
await test("all seventeen new custom functions exist", (): void => {
  for (const name of required) assert.equal(typeof bindings[name], "function", name);
});
const rows = await results();
const path = process.env.RICEMATH_CGT_WASM;
assert.ok(path, "RICEMATH_CGT_WASM must name the wasm module");
const module = await load(await readFile(path));
function argumentsFor(name: string, text: string): unknown[] {
  const parts = text.split(";");
  const list = (s = ""): bigint[] => (s === "empty" ? [] : s.split(",").map(BigInt));
  if (name === "blue_red_string_value")
    return [parts[0] === "empty" ? [] : Array.from(parts[0] ?? "").map((c) => c === "B")];
  if (name === "green_graph_value")
    return [parts[0] === "empty" ? [] : parts[0]?.split(",").map((e) => e.split("-").map(Number))];
  if (name === "green_tree_value") return [list(parts[0]).map(Number)];
  if (name === "moore_nim_is_p_position") return [Number(parts[1]), list(parts[0])];
  if (name.endsWith("_position") || name.endsWith("_winning_move")) return [list(parts[0])];
  return parts.map(BigInt);
}
function worksheet(value: unknown): unknown {
  if (typeof value === "bigint")
    return value <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(value) : 0;
  if (typeof value === "boolean") return Number(value);
  return Array.isArray(value) ? value.map(worksheet) : value;
}
function outputBits(name: string, value: Cell | Cell[][]): bigint[] {
  const values = Array.isArray(value) ? value.flat() : [value];
  if (name === "blue_red_string_value")
    return [BigInt.asUintN(64, BigInt(values[0] as number | string)), bits(Number(values[1]))];
  if (name.endsWith("_winning_move"))
    return [bits(Number(values[0])), bits(Number(values[1])), BigInt(values[2] as number | string)];
  if (typeof value === "boolean") return [bits(Number(value))];
  const integer = BigInt(value as number | string);
  return name.endsWith("_128") ? [BigInt.asUintN(64, integer), integer >> 64n] : [integer];
}
await test("every bound native fixture preserves bits or maps its Excel error", async (t): Promise<void> => {
  const source = await fixtures();
  assert.equal(source.length, rows.length);
  let replayed = 0,
    wide = 0;
  const unbound = new Map<string, number>();
  for (const [i, row] of rows.entries()) {
    const [, id, name = "", label, input = "", output = "", status = ""] = row;
    const fixture = source[i];
    assert.ok(fixture);
    assert.deepEqual([name, label], fixture.slice(0, 2));
    assert.equal(module.functionNames[Number(id)], name);
    const fn = bindings[name];
    if (!fn) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const original = argumentsFor(name, fixture[2] ?? "");
    const raw = original
      .flat(2)
      .flatMap((v): bigint[] =>
        typeof v === "bigint"
          ? name.endsWith("_128")
            ? [BigInt.asUintN(64, v), v >> 64n]
            : [v]
          : [bits(Number(v))],
      );
    assert.deepEqual(raw, slots(input), `${name} input slots`);
    const safe = original.map(worksheet);
    const hasWide = original
      .flat(2)
      .some((v) => typeof v === "bigint" && v > BigInt(Number.MAX_SAFE_INTEGER));
    // Worksheet numbers cannot carry wide inputs; inject exact operands only at the engine boundary.
    setEngine(
      hasWide
        ? {
            ...module,
            f64: new Proxy(module.f64, {
              get(target, member): unknown {
                const method = Reflect.get(target, member) as (...args: unknown[]) => unknown;
                return (...args: unknown[]): unknown => {
                  assert.deepEqual(args, safe);
                  return Reflect.apply(method, target, original);
                };
              },
            }),
          }
        : module,
    );
    const args =
      name === "moore_nim_is_p_position"
        ? [[safe[1]], safe[0]]
        : safe.map((v) => (Array.isArray(v) && name !== "green_graph_value" ? [v] : v));
    const invoke = (): Cell | Cell[][] => fn(...(args as never[]));
    if (Number(status) !== 0) {
      assert.throws(
        invoke,
        (error: unknown): boolean => {
          assert.ok(error instanceof Error);
          assert.match(error.message, /#NUM!/);
          if (row[7] !== "-") assert.ok(error.message.includes(`${row[7] ?? ""}:`));
          return true;
        },
        `${name} ${label ?? ""}`,
      );
    } else assert.deepEqual(outputBits(name, invoke()), slots(output), `${name} ${label ?? ""}`);
    replayed += 1;
    wide += Number(hasWide);
  }
  setEngine(module);
  assert.ok(replayed > 0);
  t.diagnostic(
    `Excel replay: ${String(replayed)} equal-bit/error rows; ${String(wide)} wide-input engine adaptations; ${String(rows.length - replayed)} unbound rows: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});
await test("worksheet validation, range order, and mapped core failures", (): void => {
  setEngine(module);
  for (const name of required) {
    const fn = bindings[name];
    assert.ok(fn);
    const range = name.endsWith("_position") || name.endsWith("_winning_move");
    for (const bad of [-1, 0.5, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1]) {
      const args = range ? [[[bad]], 1] : [bad, 1];
      assert.throws(() => fn(...(args as never[])), /#NUM!/);
      if (!range && fn.length === 2) assert.throws(() => fn(...([1, bad] as never[])), /#NUM!/);
    }
  }
  assert.deepEqual(functions.nim_winning_move([[3, 4], [5]]), [[true, 0, 1]]);
  assert.deepEqual(functions.staircase_nim_winning_move([[2, 0], [1]]), [[true, 0, 1]]);
  assert.equal(functions.moore_nim_is_p_position([[1], [1]], 1), true);
  assert.throws(() => functions.moore_nim_is_p_position([[]], 0), /#NUM!.*k/);
  assert.throws(() => functions.moore_nim_is_p_position([[]], 2 ** 32), /#NUM!.*k/);
  assert.throws(() => functions.nim_power(1, -1), /#NUM!.*e/);
  assert.throws(() => functions.nim_discrete_log(1, 2), /#NUM!/);
});
