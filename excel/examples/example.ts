import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/cgt.js";
import { call, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Cell = number | string | boolean;
function format(value: Cell | Cell[][]): string {
  if (Array.isArray(value))
    return value.map((row): string => row.map(format).join("  ")).join("; ");
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}
function print(formula: string, compute: () => Cell | Cell[][]): void {
  let result: string;
  try {
    result = format(compute());
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    result = error.message;
  }
  console.log(`${formula.padEnd(42)} | ${result}`);
}
const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
const module = await load(await readFile(path));
setEngine(module);
console.log(`${"Formula / diagnostic".padEnd(42)} | Result`);
print("=CGT.NIM_PRODUCT(12345,6789)", (): Cell => functions.nim_product(12345, 6789));
print("=CGT.BLUE_RED_STRING_VALUE({1,0,1})", (): Cell[][] =>
  functions.blue_red_string_value([[1, 0, 1]]),
);
print("=CGT.SUBTRACTION_PERIOD({1,3})", (): Cell[][] => functions.subtraction_period([[1, 3]]));
print("=CGT.BIRTHDAY({3,1})", (): Cell => functions.birthday([[3, 1]]));
print("=CGT.WYTHOFF_PAIR(10)", (): Cell[][] => functions.wythoff_pair(10));
print("=CGT.NIM_INVERSE(0)", (): Cell => functions.nim_inverse(0));
// Exercise the ABI error mapping without changing the worksheet functions.
print("ABI diagnostic (unknown function)", (): Cell[][] =>
  call((): Cell[][] => [Array.from(module.f64.call("unknown", []))], "example"),
);
