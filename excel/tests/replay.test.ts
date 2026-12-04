import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cgt.js";
import type { GameTree, DyadicInput } from "../../wasm/js/cgt.js";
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

await test("all seventeen new custom functions exist", (): void => {
  for (const name of required) assert.equal(typeof bindings[name], "function", name);
  assert.deepEqual(slots("-"), []);
  assert.equal(number(bits(1)), 1);
});
const rows = await results();
const path = process.env.RICEMATH_CGT_WASM;
assert.ok(path, "RICEMATH_CGT_WASM must name the wasm module");
const module = await load(await readFile(path));
function extraArguments(name: string, raw: bigint[]): unknown[] {
  let at = 0;
  const num = (): number => number(raw[at++] ?? 0n);
  const d = (): DyadicInput => ({ numerator: BigInt.asIntN(64, raw[at++] ?? 0n), exponent: num() });
  const bound = (): DyadicInput | null => {
    const found = num();
    const value = d();
    return found ? value : null;
  };
  const game = (): GameTree => {
    if (num() === 0) return { number: d() };
    const nl = num(),
      nr = num();
    return { left: Array.from({ length: nl }, game), right: Array.from({ length: nr }, game) };
  };
  if (name === "thermograph") return [game()];
  if (name === "simplest_between") return [bound(), bound()];
  if (["birthday", "canonical_options", "thermograph_of_number"].includes(name)) return [d()];
  if (name === "sign_expansion") return [d(), num()];
  if (name === "from_sign_expansion" || name === "subtraction_period") return [raw.map(number)];
  if (name === "subtraction_grundy") return [num(), raw.slice(at).map(number)];
  if (["octal_grundy", "octal_period", "hex_grundy"].includes(name))
    return [num(), String.fromCodePoint(...raw.slice(at).map(number))];
  return raw;
}
function argumentsFor(name: string, text: string, raw: bigint[]): unknown[] {
  const parts = text.split(";");
  const list = (s = ""): bigint[] => (s === "empty" ? [] : s.split(",").map(BigInt));
  if (name === "blue_red_string_value")
    return [parts[0] === "empty" ? [] : Array.from(parts[0] ?? "").map((c) => c === "B")];
  if (name === "green_graph_value")
    return [parts[0] === "empty" ? [] : parts[0]?.split(",").map((e) => e.split("-").map(Number))];
  if (name === "green_tree_value") return [list(parts[0]).map(Number)];
  if (name === "moore_nim_is_p_position") return [Number(parts[1]), list(parts[0])];
  if (module.functionNames.indexOf(name) >= 22) return extraArguments(name, raw);
  if (name.endsWith("_position") || name.endsWith("_winning_move")) return [list(parts[0])];
  return module.functionNames.indexOf(name) >= 22 ? extraArguments(name, raw) : parts.map(BigInt);
}
function worksheet(value: unknown): unknown {
  if (typeof value === "bigint")
    return value <= BigInt(Number.MAX_SAFE_INTEGER) && value >= BigInt(Number.MIN_SAFE_INTEGER)
      ? Number(value)
      : 0;
  if (typeof value === "boolean") return Number(value);
  if (Array.isArray(value)) return value.map(worksheet);
  if (value && typeof value === "object")
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, worksheet(v)]));
  return value;
}
function containsWide(value: unknown): boolean {
  if (typeof value === "bigint") return value !== 0n && worksheet(value) === 0;
  return value !== null && typeof value === "object" && Object.values(value).some(containsWide);
}
function excelArgs(name: string, safe: unknown[]): unknown[] {
  const dyadic = (value: unknown): number[][] =>
    value === null ? [] : [Object.values(value as object) as number[]];
  if (["octal_grundy", "octal_period", "hex_grundy"].includes(name)) return [safe[1], safe[0]];
  if (name === "subtraction_grundy") return [[safe[1]], safe[0]];
  if (name === "simplest_between") return safe.map(dyadic);
  if (["birthday", "canonical_options", "thermograph_of_number", "sign_expansion"].includes(name))
    return [dyadic(safe[0]), ...safe.slice(1)];
  if (name === "thermograph") return [[], []];
  if (name === "moore_nim_is_p_position") return [[safe[1]], safe[0]];
  return safe.map((v) => (Array.isArray(v) && name !== "green_graph_value" ? [v] : v));
}
function outputBits(name: string, value: Cell | Cell[][]): bigint[] {
  const values = Array.isArray(value) ? value.flat() : [value];
  if (["blue_red_string_value", "simplest_between", "from_sign_expansion"].includes(name))
    return [BigInt.asUintN(64, BigInt(values[0] as number | string)), bits(Number(values[1]))];
  if (
    [
      "octal_grundy",
      "hex_grundy",
      "subtraction_grundy",
      "subtraction_period",
      "sign_expansion",
    ].includes(name)
  )
    return values.map((v) => bits(Number(v)));
  if (name === "octal_period") return values.map((v) => bits(Number(v)));
  if (name === "canonical_options" || name.startsWith("thermograph")) {
    const plain = name === "canonical_options" ? [0, 1, 3, 5] : [1, 3, 4, 5];
    return values.map((v, i) =>
      plain.includes(i) || (i >= 6 && i % 2 === 1)
        ? bits(Number(v))
        : BigInt.asUintN(64, BigInt(v as number | string)),
    );
  }
  if (name === "wythoff_pair") return values.map((v) => BigInt(v as number | string));
  if (name === "wythoff_winning_move")
    return [bits(Number(values[0])), ...values.slice(1).map((v) => BigInt(v as number | string))];
  if (name.endsWith("_winning_move"))
    return [bits(Number(values[0])), bits(Number(values[1])), BigInt(values[2] as number | string)];
  if (typeof value === "boolean") return [bits(Number(value))];
  const integer = BigInt(value as number | string);
  return name.endsWith("_128") ? [BigInt.asUintN(64, integer), integer >> 64n] : [integer];
}
function memberName(name: string): string {
  return name.replace(/_([a-z0-9])/g, (_, c: string): string => c.toUpperCase());
}
function coverage(available: Record<string, Custom>): void {
  for (const member of Object.keys(module.f64)) {
    const name = module.functionNames.find((n) => memberName(n) === member);
    assert.ok(name && typeof available[name] === "function", `missing custom function: ${member}`);
  }
}
await test("Given a missing custom function, when coverage runs, then it names the member", (): void => {
  coverage(bindings);
  for (const name of module.functionNames) {
    const incomplete = Object.fromEntries(Object.entries(bindings).filter(([key]) => key !== name));
    assert.throws(
      () => {
        coverage(incomplete);
      },
      new RegExp(memberName(name)),
    );
  }
});
await test("every bound native fixture preserves bits or maps its Excel error", async (t): Promise<void> => {
  const source = await fixtures();
  assert.equal(source.length, rows.length);
  let replayed = 0,
    wide = 0;
  for (const [i, row] of rows.entries()) {
    const [, id, name = "", label, input = "", output = "", status = ""] = row;
    const fixture = source[i];
    assert.ok(fixture);
    assert.deepEqual([name, label], fixture.slice(0, 2));
    assert.equal(module.functionNames[Number(id)], name);
    const fn = bindings[name];
    assert.ok(fn, `missing custom function: ${name}`);
    const original = argumentsFor(name, fixture[2] ?? "", slots(input));
    const safe = original.map(worksheet);
    const hasWide = containsWide(original);
    const adapted = hasWide || name === "thermograph";
    const args = excelArgs(name, safe);
    let calls = 0;
    setEngine({
      ...module,
      f64: new Proxy(module.f64, {
        get(target, member): unknown {
          assert.equal(member, memberName(name), `wrapper member for ${name}`);
          const method = Reflect.get(target, member) as (...args: unknown[]) => unknown;
          return (...actual: unknown[]): unknown => {
            calls += 1;
            if (!adapted) assert.deepEqual(actual.map(worksheet), safe);
            return Reflect.apply(method, target, adapted ? original : actual);
          };
        },
      }),
    });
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
    if (Number(status) === 0) assert.equal(calls, 1, name);
    replayed += 1;
    wide += Number(hasWide);
  }
  setEngine(module);
  assert.equal(replayed, rows.length);
  t.diagnostic(
    `Excel replay: ${String(replayed)} equal-bit/error rows; ${String(wide)} wide-input engine adaptations; ${String(rows.length - replayed)} unbound rows`,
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
