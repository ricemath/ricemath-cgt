import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export const tables = [
  "tests/fixtures/exact.tsv",
  "tests/data/green_graph.tsv",
  "tests/data/hex_games.tsv",
  "tests/data/nim128.tsv",
  "tests/data/nim_log.tsv",
  "tests/data/nim_variants.tsv",
];
export async function fixtures(): Promise<string[][]> {
  const files = await Promise.all(
    tables.map((path): Promise<string> =>
      readFile(new URL(`../../../${path}`, import.meta.url), "utf8"),
    ),
  );
  return files.flatMap((file): string[][] =>
    file
      .split(/\r?\n/)
      .filter((line) => line !== "" && !line.startsWith("#") && !line.startsWith("function\t"))
      .map((line) => line.split("\t")),
  );
}
export function slots(text: string): bigint[] {
  assert.match(text, /^(?:-|[0-9a-f]{16}(?:,[0-9a-f]{16})*)$/);
  return text === "-" ? [] : text.split(",").map((hex) => BigInt(`0x${hex}`));
}
export function number(bits: bigint): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, bits, true);
  return view.getFloat64(0, true);
}
export function bits(value: number): bigint {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true);
}
export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_CGT_RESULTS;
  assert.ok(path, "RICEMATH_CGT_RESULTS must name the native fixture results");
  const lines = (await readFile(path, "utf8")).trimEnd().split(/\r?\n/);
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  return lines.map((line) => {
    const fields = line.split("\t");
    assert.equal(fields.length, 8);
    assert.equal(fields[0], "R");
    return fields;
  });
}
