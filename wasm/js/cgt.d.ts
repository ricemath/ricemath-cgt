// Declarations of wasm/js/cgt.js (hand-written).

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NULL_POINTER: 3;
  PANIC: 4;
  UNKNOWN_ERROR: 5;
  BAD_CALL: 100;
}>;

export class CgtError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}

export type U64 = bigint | number;
export type U128 = bigint | number;
export interface Dyadic { readonly numerator: bigint; readonly exponent: number; }
export interface DyadicInput { numerator: bigint | number; exponent: number; }
export type GameTree = { number: DyadicInput } | { left?: GameTree[]; right?: GameTree[] };
export type WallPoint = readonly [time: Dyadic, value: Dyadic];

export interface HeapMove { readonly found: boolean; readonly heap: number; readonly size: bigint; }
export interface StepMove { readonly found: boolean; readonly step: number; readonly coins: bigint; }
export interface PeriodValues {
  readonly found: boolean;
  readonly start: number;
  readonly period: number;
  readonly values: readonly number[];
}
export interface Period { readonly start: number; readonly period: number; }
export interface Options { readonly left: Dyadic | null; readonly right: Dyadic | null; }
export interface Thermograph {
  readonly mast: Dyadic;
  readonly temperature: Dyadic;
  readonly left_wall: readonly WallPoint[];
  readonly right_wall: readonly WallPoint[];
}
export interface Pair { readonly a: bigint; readonly b: bigint; }
export interface PairMove { readonly found: boolean; readonly a: bigint; readonly b: bigint; }

export interface Functions {
  blueRedStringValue(blue: boolean[]): Dyadic;
  greenTreeValue(parent: number[]): bigint;
  greenGraphValue(edges: [number, number][]): bigint;
  nimProduct(a: U64, b: U64): bigint;
  nimSquare(a: U64): bigint;
  nimPower(a: U64, e: U64): bigint;
  nimInverse(a: U64): bigint;
  nimSqrt(a: U64): bigint;
  nimTrace(a: U64): bigint;
  nimOrder(a: U64): bigint;
  nimDiscreteLog(base: U64, a: U64): bigint;
  nimIsPrimitive(a: U64): boolean;
  nimProduct128(a: U128, b: U128): bigint;
  nimSquare128(a: U128): bigint;
  nimPower128(a: U128, e: U128): bigint;
  nimInverse128(a: U128): bigint;
  nimWinningMove(heaps: U64[]): HeapMove;
  misereNimIsPPosition(heaps: U64[]): boolean;
  mooreNimIsPPosition(k: number, heaps: U64[]): boolean;
  staircaseNimWinningMove(coins: U64[]): StepMove;
  laskerNimGrundy(n: U64): bigint;
  laskerNimIsPPosition(heaps: U64[]): boolean;
  octalGrundy(outLen: number, code: string): readonly number[];
  octalPeriod(outLen: number, code: string): PeriodValues;
  hexGrundy(outLen: number, code: string): readonly number[];
  subtractionGrundy(outLen: number, set: number[]): readonly number[];
  subtractionPeriod(set: number[]): Period;
  birthday(x: DyadicInput): bigint;
  simplestBetween(lo: DyadicInput | null, hi: DyadicInput | null): Dyadic;
  signExpansion(x: DyadicInput, outLen: number): readonly number[];
  fromSignExpansion(signs: number[]): Dyadic;
  canonicalOptions(x: DyadicInput): Options;
  thermographOfNumber(x: DyadicInput): Thermograph;
  thermograph(game: GameTree): Thermograph;
  wythoffPair(k: U64): Pair;
  isWythoffPPosition(a: U64, b: U64): boolean;
  wythoffWinningMove(a: U64, b: U64): PairMove;
}

export interface Precision {
  /** Calls a function by name on raw slots; a bigint is written as a bit pattern. */
  call(name: string, args?: (number | bigint)[]): Float64Array;
}

export interface Module {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: string[];
  f64: Precision & Functions;
}

/** With no argument, loads the `cgt.wasm` file packaged next to `cgt.js`. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
