import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { spawnSync } from "node:child_process";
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
  const alternating = Array.from({ length: 63 }, (_, i): boolean => i % 2 === 0);
  for (const blue of [
    [],
    [true],
    [true, false, true],
    [false, false],
    alternating,
    alternating.map((edge): boolean => !edge),
  ]) {
    const value = module.f64.blueRedStringValue(blue);
    assert.deepEqual(blue_red_string_value([blue.map(Number)]), [
      [integer(value.numerator), value.exponent],
    ]);
  }
  for (const parent of [
    [],
    [0],
    [0, 1, 2],
    [0, 0, 1],
    Array.from({ length: 256 }, (_, i): number => i),
  ]) {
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
    ["parent", (): unknown => green_tree_value([Array<number>(257).fill(0)])],
    [
      "edges",
      (): unknown => green_graph_value(Array.from({ length: 257 }, (): number[] => [0, 1])),
    ],
    ["edges", (): unknown => green_graph_value([[0]])],
    ["edges", (): unknown => green_graph_value([[0, 1, 2]])],
    ["edges", (): unknown => green_graph_value([[0, 257]])],
    ["blue", (): unknown => blue_red_string_value([[2]])],
    ["blue", (): unknown => blue_red_string_value([alternatingOverflow()])],
    ["a", (): unknown => nim_product(-1, 1)],
    ["a", (): unknown => nim_product(Infinity, 1)],
    ["b", (): unknown => nim_product(1, 0.5)],
    ["a", (): unknown => nim_product(Number.MAX_SAFE_INTEGER + 1, 1)],
  ];
  for (const [input, fn] of cases) assert.throws(fn, new RegExp(`#NUM!.*${input}`));
});

function alternatingOverflow(): number[] {
  return Array.from({ length: 64 }, (_, i): number => i % 2);
}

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

async function snapshot(directory: URL): Promise<unknown[]> {
  return Promise.all(
    (await readdir(directory, { withFileTypes: true })).map(async (entry): Promise<unknown> => {
      const path = new URL(entry.name + (entry.isDirectory() ? "/" : ""), directory);
      return entry.isDirectory() ? snapshot(path) : [entry.name, await readFile(path, "utf8")];
    }),
  );
}
const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelGate = gate.slice(gate.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:'));
await test("Excel gate skips absent tools and leaves the package unchanged", async (): Promise<void> => {
  const directory = new URL("../", import.meta.url);
  const before = await snapshot(directory);
  const result = spawnSync(
    "bash",
    [
      "-c",
      `set -euo pipefail
    step() { :; }
    have() { echo "SKIPPED: $1 is not installed"; return 1; }
    ${excelGate}`,
    ],
    { encoding: "utf8", env: { ...process.env, RICEMATH_JS_TOOLS: "/dev/null" } },
  );
  assert.equal(result.status, 0, result.stderr);
  for (const tool of ["tsc", "eslint", "prettier", "node"]) {
    assert.ok(result.stdout.includes(`SKIPPED: ${tool} is not installed`));
  }
  assert.ok(result.stdout.trimEnd().endsWith("GATE GREEN"));
  assert.deepEqual(await snapshot(directory), before);
});
await test("gate enforces a named lint rule and reason without eslint", (): void => {
  const script = excelGate.split("-exec perl -ne '")[1]?.split("' {} +")[0];
  assert.ok(script);
  const directive = "eslint-" + "disable-next-line";
  for (const comment of [`// ${directive}`, `// ${directive} no-console`]) {
    const result = spawnSync("perl", ["-ne", script], { input: comment, encoding: "utf8" });
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /:1: expected named eslint rule and a -- reason/);
  }
  const valid = spawnSync("perl", ["-ne", script], {
    input: `// ${directive} no-console -- explain the exception`,
    encoding: "utf8",
  });
  assert.equal(valid.status, 0, valid.stderr);
});
