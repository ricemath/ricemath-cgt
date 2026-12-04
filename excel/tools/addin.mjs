import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => readFileSync(resolve(root, path), "utf8");
const requireValue = (condition, message) => {
  if (!condition) throw new Error(message);
};
function shape(type) {
  const matrix = type.includes("[][]") || type === "Cells";
  const base = type.replaceAll("[][]", "").trim();
  return {
    type: ["number", "string", "boolean"].includes(base) ? base : "any",
    dimensionality: matrix ? "matrix" : "scalar",
  };
}
function metadata(check) {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    const blocks = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([\s\S]*?)\):\s*([^{}]+)\{/g;
    for (const [, block, name, args, returns] of source.matchAll(blocks)) {
      if (!block.includes("@customfunction")) continue;
      const doc = block.replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      const description = doc.split("@")[0].trim();
      requireValue(id && description, `${id ?? name}: description required`);
      const parameters = args
        .split(",")
        .filter((p) => p.trim())
        .map((param) => {
          const [key, type] = param.trim().split(/:\s*/);
          const text = new RegExp(`@param ${key}([^\\n]*)`).exec(doc)?.[1]?.trim();
          requireValue(text, `${id}: @param ${key} text required`);
          return { name: key, description: text, ...shape(type) };
        });
      requireValue(/@returns\s+\S/.test(doc), `${id}: result description required`);
      functions.push({ id, name: id, description, parameters, result: shape(returns.trim()) });
    }
  }
  requireValue(functions.length > 0, "No custom functions found");
  requireValue(
    new Set(functions.map((f) => f.id)).size === functions.length,
    "Duplicate function id",
  );
  const output = `${JSON.stringify({ functions }, null, 2)}\n`;
  const path = "excel/generated/functions.json";
  if (!check) {
    mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    writeFileSync(resolve(root, path), output);
  } else {
    const actual = existsSync(resolve(root, path)) ? read(path).split("\n") : [];
    let id = functions[0].id;
    for (const [i, line] of output.split("\n").entries()) {
      id = /"id": "([^"]+)"/.exec(line)?.[1] ?? id;
      requireValue(line === actual[i], `${id}: ${path} differs at line ${i + 1}`);
    }
    requireValue(
      actual.length === output.split("\n").length,
      `${id}: ${path} differs at line ${output.split("\n").length + 1}`,
    );
  }
}
// Parse the manifest's XML subset; reject declarations of external entities and DTDs.
function xml(text) {
  const stack = [],
    nodes = [];
  const tokens =
    /<!--[\s\S]*?-->|<\?xml\s[^?]*\?>|<\/?[A-Za-z_][\w:.-]*(?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*\s*\/?>|[^<]+/g;
  let end = 0,
    roots = 0;
  for (const match of text.matchAll(tokens)) {
    const token = match[0];
    requireValue(match.index === end, "Malformed XML");
    end += token.length;
    if (token.startsWith("<!--") || token.startsWith("<?xml")) continue;
    requireValue(
      !/&(?!(?:amp|lt|gt|apos|quot|#\d+|#x[\da-fA-F]+);)/.test(token),
      "Invalid XML entity",
    );
    if (!token.startsWith("<")) {
      requireValue(stack.length || !token.trim(), "Text outside XML root");
      if (stack.length) stack.at(-1).text += token;
    } else if (token.startsWith("</")) {
      requireValue(stack.pop()?.name === token.slice(2, -1).trim(), "Mismatched XML tag");
    } else {
      const name = /^<([^\s/>]+)/.exec(token)[1];
      const attrs = {};
      for (const [, key, , value] of token.matchAll(/([\w:.-]+)\s*=\s*(["'])(.*?)\2/g)) {
        requireValue(!(key in attrs), "Duplicate XML attribute");
        attrs[key] = value;
      }
      const node = { name, attrs, text: "" };
      if (!stack.length) roots++;
      nodes.push(node);
      if (!token.endsWith("/>")) stack.push(node);
    }
  }
  requireValue(end === text.length && !stack.length && roots === 1, "Incomplete XML");
  return nodes;
}
const assets = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/src/register.js": "excel/src/register.ts",
  "excel/src/functions.js": "excel/src/functions.ts",
  "excel/src/engine.js": "excel/src/engine.ts",
  "excel/generated/functions.json": "excel/generated/functions.json",
  "manifest.xml": "excel/manifest.xml",
  "wasm/js/cgt.js": "wasm/js/cgt.js",
};
function manifest() {
  const nodes = xml(read("excel/manifest.xml"));
  const find = (name) => nodes.find((n) => n.name === name);
  requireValue(
    /^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(find("Id")?.text ?? ""),
    "GUID Id required",
  );
  requireValue(
    find("Version")?.text === `${JSON.parse(read("excel/package.json")).version}.0`,
    "Version mismatch",
  );
  const strings = nodes.filter((n) => n.name === "bt:String");
  const namespace = find("Namespace")?.attrs.resid;
  requireValue(
    strings.find((n) => n.attrs.id === namespace)?.attrs.DefaultValue === "CGT",
    "Namespace must be CGT",
  );
  const resources = nodes.filter((n) => n.name === "bt:Url");
  for (const node of nodes.filter((n) => n.attrs.resid)) {
    requireValue(
      nodes.some((n) => n.attrs.id === node.attrs.resid),
      `Missing resource ${node.attrs.resid}`,
    );
  }
  for (const node of [
    ...resources,
    ...nodes.filter((n) => n.name === "SourceLocation" && n.attrs.DefaultValue),
  ]) {
    const url = new URL(node.attrs.DefaultValue);
    const path = url.pathname.slice(1);
    requireValue(
      url.origin === "https://localhost:3000" && !url.search && !url.hash,
      "Invalid resource origin",
    );
    requireValue(
      Object.hasOwn(assets, path) && existsSync(resolve(root, assets[path])),
      `Missing build resource ${path}`,
    );
  }
  requireValue(resources.length >= 3, "Page, script and metadata resources required");
}
function build(out) {
  requireValue(out, "build requires an output directory");
  manifest();
  metadata(true);
  const destination = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", destination],
    { stdio: "inherit" },
  );
  requireValue(result.status === 0, "tsc failed");
  for (const [path, source] of Object.entries(assets).filter(([, s]) => !s.endsWith(".ts"))) {
    mkdirSync(dirname(resolve(destination, path)), { recursive: true });
    copyFileSync(resolve(root, source), resolve(destination, path));
  }
  const wasm = resolve(root, "target/wasm/ricemath_cgt_wasm.wasm");
  if (existsSync(wasm))
    copyFileSync(wasm, resolve(destination, "excel/src/ricemath_cgt_wasm.wasm"));
  else console.log("SKIPPED: ricemath_cgt_wasm.wasm is not built");
}
try {
  const [command, option, ...extra] = process.argv.slice(2);
  requireValue(!extra.length, "Too many arguments");
  if (command === "functions-json" && (!option || option === "--check"))
    metadata(option === "--check");
  else if (command === "check-manifest" && !option) manifest();
  else if (command === "build") build(option);
  else throw new Error("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
