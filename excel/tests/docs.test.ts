import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const exactUrl = new URL("../../tests/fixtures/exact.tsv", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
const documentUrl = new URL("../../docs/excel.md", import.meta.url);
function block(document: string, language: string): { text: string; line: number } {
  const start = document.indexOf(marker);
  assert.ok(start >= 0, "example output marker is missing");
  const fence = `\n\x60\x60\x60${language}\n`;
  const offset = document.indexOf(fence, start);
  assert.ok(offset >= 0, `${language} block is missing`);
  const body = offset + fence.length;
  const end = document.indexOf("\n\x60\x60\x60", body);
  assert.ok(end >= 0, `${language} block is not closed`);
  return {
    text: document.slice(body, end) + "\n",
    line: document.slice(0, body).split("\n").length,
  };
}
function checkOutput(document: string, actual: string): void {
  const expected = block(document, "text");
  const wanted = expected.text.split("\n");
  const got = actual.split("\n");
  for (let i = 0; i < Math.max(wanted.length, got.length); i++) {
    assert.equal(
      got[i],
      wanted[i],
      `docs/excel.md:${String(expected.line + i)}: output line differs`,
    );
  }
}
await test(
  "Given the head, when the example runs, then the documented output and source match",
  async (): Promise<void> => {
    const document = await readFile(documentUrl, "utf8");
    const wasm = process.env.RICEMATH_CGT_WASM;
    assert.ok(wasm, "RICEMATH_CGT_WASM must name the wasm module");
    const result = spawnSync(
      process.execPath,
      [
        "--experimental-strip-types",
        fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
        wasm,
      ],
      { encoding: "utf8", timeout: 10000 },
    );
    assert.equal(result.status, 0, result.stderr);
    checkOutput(document, result.stdout);
    assert.equal(
      block(document, "ts").text,
      await readFile(new URL("../examples/example.ts", import.meta.url), "utf8"),
    );
  },
);
await test(
  "Given one changed output line, when checked, then the failure names its document line",
  async (): Promise<void> => {
    const document = await readFile(documentUrl, "utf8");
    const expected = block(document, "text");
    const lines = expected.text.trimEnd().split("\n");
    for (const [index, line] of lines.entries()) {
      const changed = document.replace(
        expected.text,
        expected.text.replace(line + "\n", line + " changed\n"),
      );
      assert.throws(
        (): void => {
          checkOutput(changed, expected.text);
        },
        {
          message: new RegExp(
            `docs/excel\\.md:${String(expected.line + index)}: output line differs`,
          ),
        },
      );
    }
    assert.throws((): void => {
      block("", "text");
    }, /marker is missing/);
  },
);
await test(
  "Given the document, when read, then all sections, IDs and owner steps exist without unfinished text",
  async (): Promise<void> => {
    const document = await readFile(documentUrl, "utf8");
    for (const section of [
      "Install",
      "Quick start",
      "Functions",
      "Errors",
      "Number types",
      "Accuracy",
      "Release notes",
      "Help",
      "Technical notes",
    ]) {
      assert.ok(document.includes(`## ${section}\n`), section);
    }
    for (const section of ["How it works", "Build and sideload", "Lint and tests", "Example"]) {
      assert.ok(document.includes(`### ${section}\n`), section);
    }
    assert.doesNotMatch(document, /TODO/);
    assert.match(document, /owner steps/i);
    const metadata: unknown = JSON.parse(
      await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
    );
    assert.ok(metadata && typeof metadata === "object" && "functions" in metadata);
    assert.ok(Array.isArray(metadata.functions));
    for (const item of metadata.functions as unknown[]) {
      assert.ok(item && typeof item === "object" && "id" in item && typeof item.id === "string");
      assert.ok(document.includes(`\x60CGT.${item.id}\x60`), item.id);
    }
    const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
    assert.equal(readme.split("- [Excel add-in](docs/excel.md)").length, 2);
  },
);

await test(
  "Given the page examples, when compared with the exact table, then every result matches",
  async (): Promise<void> => {
    const document = await readFile(documentUrl, "utf8");
    const rows = (await readFile(exactUrl, "utf8"))
      .split("\n")
      .map((line): string[] => line.split("\t"));
    const pattern =
      /<!-- example (\w+) (\S+) -->\s+```text\n[^\n]*\n\s*```\s+```text\n\s*exact result: ([^\n]*)\n\s*```/g;
    const found = [...document.matchAll(pattern)];
    assert.ok(found.length >= 20, "too few examples");
    for (const [, name, args, result] of found) {
      assert.ok(
        rows.some(
          (row): boolean =>
            row[0] === name && row[2] === args && row[3] === "-" && row[4] === result,
        ),
        `example differs from the exact table: ${String(name)}`,
      );
    }
    assert.ok(document.includes("=CGT.NIM_PRODUCT(12345,6789)\n```\n\n```text\n8226\n```"));
  },
);
