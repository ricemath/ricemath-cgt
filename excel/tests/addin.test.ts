import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import type { TestContext } from "node:test";
import * as functions from "../src/functions.ts";
function sandbox(t: TestContext): string {
  const root = mkdtempSync(join(tmpdir(), "cgt-addin-"));
  cpSync("excel", join(root, "excel"), { recursive: true });
  t.diagnostic(`isolated add-in: ${root}`);
  return root;
}
function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], {
    cwd: root,
    encoding: "utf8",
    timeout: 10000,
  });
}
await test("Given the JSDoc, when checked, then 37 function records and the registration map agree", (): void => {
  assert.equal(run(".", "functions-json", "--check").status, 0);
  const metadata: unknown = JSON.parse(readFileSync("excel/generated/functions.json", "utf8"));
  assert.ok(metadata && typeof metadata === "object" && "functions" in metadata);
  assert.ok(Array.isArray(metadata.functions));
  const ids = metadata.functions.map((item: unknown): string => {
    assert.ok(item && typeof item === "object" && "id" in item && typeof item.id === "string");
    return item.id;
  });
  assert.equal(ids.length, 37);
  const source = readFileSync("excel/src/register.ts", "utf8");
  const entries = [...source.matchAll(/^  ([A-Z_0-9]+): functions\.([a-z_0-9]+),$/gm)];
  assert.deepEqual(entries.map((m) => m[1]).sort(), ids.sort());
  assert.deepEqual(entries.map((m) => m[2]).sort(), Object.keys(functions).sort());
});
await test("Given changed parameter text, when checked, then the function and first line are named without writes", (t): void => {
  const root = sandbox(t);
  const path = join(root, "excel/src/functions.ts");
  const generated = join(root, "excel/generated/functions.json");
  const before = readFileSync(generated, "utf8");
  writeFileSync(
    path,
    readFileSync(path, "utf8").replace("@param blue Edge", "@param blue Changed edge"),
  );
  const result = run(root, "functions-json", "--check");
  assert.equal(result.status, 1);
  assert.match(String(result.stderr), /BLUE_RED_STRING_VALUE.*line \d+/);
  assert.equal(readFileSync(generated, "utf8"), before);
});
await test("Given missing documentation, when generated, then the affected function is named", (t): void => {
  const root = sandbox(t);
  const path = join(root, "excel/src/functions.ts");
  const original = readFileSync(path, "utf8");
  for (const source of [
    original.replace(/Evaluate a Blue-Red[^\n]+/, ""),
    original.replace(/@param blue[^\n]+/, "@param blue"),
  ]) {
    writeFileSync(path, source);
    const result = run(root, "functions-json");
    assert.equal(result.status, 1);
    assert.match(String(result.stderr), /BLUE_RED_STRING_VALUE/);
  }
});
await test("Given a valid manifest, when checked, then it passes; invalid namespace, resource, XML or version fails", (t): void => {
  const root = sandbox(t);
  const path = join(root, "excel/manifest.xml");
  const original = readFileSync(path, "utf8");
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [from, to] of [
    ['DefaultValue="CGT"', 'DefaultValue="OTHER"'],
    ["/excel/src/functions.html", "/missing.html"],
    ["</OfficeApp>", "</Broken>"],
    ["0.1.0.0", "0.2.0.0"],
  ]) {
    assert.ok(from && to);
    writeFileSync(path, original.replace(from, to));
    assert.equal(run(root, "check-manifest").status, 1, from);
    assert.equal(run(root, "build", "dist").status, 1, from);
  }
});
await test("Given the sources, when built, then the page, metadata, manifest and relative imports exist", (): void => {
  const out = mkdtempSync(join(tmpdir(), "cgt-build-"));
  const result = run(".", "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  for (const path of [
    "manifest.xml",
    "excel/generated/functions.json",
    "excel/src/functions.html",
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/cgt.js",
  ]) {
    assert.ok(readFileSync(join(out, path)).length, path);
  }
  if (existsSync("target/wasm/ricemath_cgt_wasm.wasm")) {
    assert.deepEqual(
      readFileSync(join(out, "excel/src/ricemath_cgt_wasm.wasm")),
      readFileSync("target/wasm/ricemath_cgt_wasm.wasm"),
    );
  } else assert.match(String(result.stdout), /SKIPPED: ricemath_cgt_wasm.wasm is not built/);
  assert.match(
    readFileSync(join(out, "excel/src/register.js"), "utf8"),
    /\.\.\/\.\.\/wasm\/js\/cgt.js/,
  );
});
