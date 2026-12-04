import { CgtError, STATUS } from "../../wasm/js/cgt.js";
import type { Module } from "../../wasm/js/cgt.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Module | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Module): void {
  current = value;
}
export function engine(): Module {
  if (!current) throw new Error("Excel engine is not set");
  return current;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T, input = ""): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof CgtError)) throw error;
    const kind = error.status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input || input}: ${error.reason}`);
  }
}
export function integer(value: number, name: string, max = Number.MAX_SAFE_INTEGER): number {
  if (!Number.isSafeInteger(value) || value < 0 || value > max) {
    throw new CgtError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      `integer in 0..${String(max)} required`,
    );
  }
  return value;
}
export function cell(value: bigint): number | string {
  return value > BigInt(Number.MAX_SAFE_INTEGER) || value < BigInt(Number.MIN_SAFE_INTEGER)
    ? value.toString()
    : Number(value);
}
