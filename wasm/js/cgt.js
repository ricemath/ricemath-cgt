// JavaScript wrapper of the ricemath-cgt WebAssembly module (see docs/wasm.md).
// ES module for Node 22 and browsers. The wrapper computes nothing: every number comes from the module.

/** The status kinds of the C library, and the status of a wrong call. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NULL_POINTER: 3,
  PANIC: 4,
  UNKNOWN_ERROR: 5,
  BAD_CALL: 100,
});

/** A failed call: `status` is the full code, `code` the kind name. */
export class CgtError extends Error {
  /**
   * @param {number} status The full status code.
   * @param {string} code The name of the kind (`invalid_input`, `bad_call`, ...).
   * @param {string} input The name of the input in the detail record.
   * @param {string} reason The reason in the detail record.
   */
  constructor(status, code, input, reason) {
    super(`${code} (${status})${input ? ` at ${input}` : ''}: ${reason}`);
    this.name = 'CgtError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

const DETAIL_FIELD = 48;
const DETAIL_REASON = 80;

/** @typedef {import('./cgt.d.ts').DyadicInput} DyadicInput */
/** @typedef {import('./cgt.d.ts').GameTree} GameTree */
/** @typedef {{ f: number } | { b: bigint }} Slot */
/** @typedef {{ f: Float64Array, u: BigUint64Array }} ResultViews */
/**
 * The exports provided by the WebAssembly module's slot protocol.
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_cgt_wasm_function_count: () => number,
 *   rm_cgt_wasm_function_name: (index: number) => number,
 *   rm_cgt_wasm_version: () => number,
 *   rm_cgt_wasm_error_ptr: () => number,
 *   rm_cgt_wasm_status_name: (status: number) => number,
 *   rm_cgt_wasm_args: (length: number) => number,
 *   rm_cgt_wasm_call: (index: number) => number,
 *   rm_cgt_wasm_result_len: () => number,
 *   rm_cgt_wasm_result_ptr: () => number
 * }} SlotExports
 */

/**
 * One row per function: member name, function name, argument names with kinds, result kind.
 * Argument kinds: u64, u128, n (number), flag, d (dyadic), a trailing [] is the rest of the list,
 * text is a string, game is a game tree, edges is a list of [u, v], bound is a dyadic or null.
 * @type {[string, string, string[], keyof typeof DECODERS][]}
 */
const TABLE = [
  ['blueRedStringValue', 'blue_red_string_value', ['blue:flag[]'], 'd'],
  ['greenTreeValue', 'green_tree_value', ['parent:n[]'], 'u64'],
  ['greenGraphValue', 'green_graph_value', ['edges:edges'], 'u64'],
  ['nimProduct', 'nim_product', ['a:u64', 'b:u64'], 'u64'],
  ['nimSquare', 'nim_square', ['a:u64'], 'u64'],
  ['nimPower', 'nim_power', ['a:u64', 'e:u64'], 'u64'],
  ['nimInverse', 'nim_inverse', ['a:u64'], 'u64'],
  ['nimSqrt', 'nim_sqrt', ['a:u64'], 'u64'],
  ['nimTrace', 'nim_trace', ['a:u64'], 'u64'],
  ['nimOrder', 'nim_order', ['a:u64'], 'u64'],
  ['nimDiscreteLog', 'nim_discrete_log', ['base:u64', 'a:u64'], 'u64'],
  ['nimIsPrimitive', 'nim_is_primitive', ['a:u64'], 'flag'],
  ['nimProduct128', 'nim_product_128', ['a:u128', 'b:u128'], 'u128'],
  ['nimSquare128', 'nim_square_128', ['a:u128'], 'u128'],
  ['nimPower128', 'nim_power_128', ['a:u128', 'e:u128'], 'u128'],
  ['nimInverse128', 'nim_inverse_128', ['a:u128'], 'u128'],
  ['nimWinningMove', 'nim_winning_move', ['heaps:u64[]'], 'heapMove'],
  ['misereNimIsPPosition', 'misere_nim_is_p_position', ['heaps:u64[]'], 'flag'],
  ['mooreNimIsPPosition', 'moore_nim_is_p_position', ['k:n', 'heaps:u64[]'], 'flag'],
  ['staircaseNimWinningMove', 'staircase_nim_winning_move', ['coins:u64[]'], 'stepMove'],
  ['laskerNimGrundy', 'lasker_nim_grundy', ['n:u64'], 'u64'],
  ['laskerNimIsPPosition', 'lasker_nim_is_p_position', ['heaps:u64[]'], 'flag'],
  ['octalGrundy', 'octal_grundy', ['outLen:n', 'code:text'], 'values'],
  ['octalPeriod', 'octal_period', ['outLen:n', 'code:text'], 'periodValues'],
  ['hexGrundy', 'hex_grundy', ['outLen:n', 'code:text'], 'values'],
  ['subtractionGrundy', 'subtraction_grundy', ['outLen:n', 'set:n[]'], 'values'],
  ['subtractionPeriod', 'subtraction_period', ['set:n[]'], 'period'],
  ['birthday', 'birthday', ['x:d'], 'u64'],
  ['simplestBetween', 'simplest_between', ['lo:bound', 'hi:bound'], 'd'],
  ['signExpansion', 'sign_expansion', ['x:d', 'outLen:n'], 'values'],
  ['fromSignExpansion', 'from_sign_expansion', ['signs:n[]'], 'd'],
  ['canonicalOptions', 'canonical_options', ['x:d'], 'options'],
  ['thermographOfNumber', 'thermograph_of_number', ['x:d'], 'thermograph'],
  ['thermograph', 'thermograph', ['game:game'], 'thermograph'],
  ['wythoffPair', 'wythoff_pair', ['k:u64'], 'pair'],
  ['isWythoffPPosition', 'is_wythoff_p_position', ['a:u64', 'b:u64'], 'flag'],
  ['wythoffWinningMove', 'wythoff_winning_move', ['a:u64', 'b:u64'], 'pairMove'],
];

/** @param {string} reason */
const bad = (reason) => new CgtError(STATUS.BAD_CALL, 'bad_call', '', reason);

/** Writes values into the slots of the argument list; a u64 goes in as its bit pattern. */
class Writer {
  constructor() {
    /** @type {Slot[]} */
    this.slots = [];
  }
  /** @param {unknown} x */
  num(x) {
    if (typeof x === 'boolean') x = x ? 1 : 0;
    if (typeof x !== 'number') throw bad('a number is needed');
    this.slots.push({ f: x });
  }
  /** @param {unknown} x */
  u64(x) {
    if (typeof x === 'number') {
      if (!Number.isSafeInteger(x) || x < 0) throw bad('a u64 is a BigInt or a safe integer');
      x = BigInt(x);
    }
    if (typeof x !== 'bigint' || x < 0n || x >= 1n << 64n) throw bad('a u64 is needed');
    this.slots.push({ b: x });
  }
  /** @param {unknown} x */
  u128(x) {
    if (typeof x === 'number') x = BigInt(x);
    if (typeof x !== 'bigint' || x < 0n || x >= 1n << 128n) throw bad('a u128 is needed');
    this.u64(x & 0xffffffffffffffffn);
    this.u64(x >> 64n);
  }
  /** @param {unknown} d */
  dyadic(d) {
    if (d === null || typeof d !== 'object') throw bad('a dyadic is { numerator, exponent }');
    const n = BigInt(/** @type {DyadicInput} */ (d).numerator);
    if (n < -(1n << 63n) || n >= 1n << 63n) throw bad('the numerator does not fit in i64');
    this.u64(BigInt.asUintN(64, n));
    this.num(/** @type {DyadicInput} */ (d).exponent);
  }
  /**
   * @param {GameTree | null | undefined} g
   * @param {number} depth
   */
  game(g, depth) {
    if (depth > 64) throw bad('the game tree is too deep');
    if (g !== null && typeof g === 'object' && 'number' in g) {
      this.num(0);
      this.dyadic(g.number);
      return;
    }
    const left = g?.left ?? [];
    const right = g?.right ?? [];
    this.num(1);
    this.num(left.length);
    this.num(right.length);
    for (const o of left) this.game(o, depth + 1);
    for (const o of right) this.game(o, depth + 1);
  }
  /**
   * @param {string} kind
   * @param {unknown} value
   */
  one(kind, value) {
    switch (kind) {
      case 'u64': return this.u64(value);
      case 'u128': return this.u128(value);
      case 'n': case 'flag': return this.num(value);
      case 'd': return this.dyadic(value);
      case 'text':
        for (const ch of String(value)) this.num(ch.codePointAt(0));
        return undefined;
      case 'game': return this.game(/** @type {GameTree | null | undefined} */ (value), 0);
      case 'edges':
        for (const [u, v] of /** @type {Iterable<[number, number]>} */ (value)) { this.num(u); this.num(v); }
        return undefined;
      case 'bound':
        this.num(value === null ? 0 : 1);
        return this.dyadic(value === null ? { numerator: 0, exponent: 0 } : value);
      default: throw bad('unknown argument kind');
    }
  }
}

/**
 * @template T
 * @param {T} o
 * @returns {Readonly<T>}
 */
const frozen = (o) => Object.freeze(o);

/**
 * Reads the result list. `r` has `f` (Float64Array) and `u` (BigUint64Array) views.
 * @param {ResultViews} r
 * @param {number} i
 */
const dyadicAt = (r, i) => frozen({ numerator: BigInt.asIntN(64, r.u[i]), exponent: r.f[i + 1] });
/** @param {ResultViews} r @param {number} i */
const flagAt = (r, i) => r.f[i] === 1;
/** @param {ResultViews} r @param {number} i */
const slice = (r, i) => Array.from(r.f.subarray(i));
/** @param {ResultViews} r @param {number} i @param {number} n */
const wall = (r, i, n) => {
  const out = [];
  for (let k = 0; k < n; k += 1) out.push(frozen([dyadicAt(r, i + 4 * k), dyadicAt(r, i + 4 * k + 2)]));
  return frozen(out);
};

/** @satisfies {Record<string, (r: ResultViews) => unknown>} */
const DECODERS = {
  d: (r) => dyadicAt(r, 0),
  u64: (r) => r.u[0],
  flag: (r) => flagAt(r, 0),
  u128: (r) => r.u[0] | (r.u[1] << 64n),
  heapMove: (r) => frozen({ found: flagAt(r, 0), heap: r.f[1], size: r.u[2] }),
  stepMove: (r) => frozen({ found: flagAt(r, 0), step: r.f[1], coins: r.u[2] }),
  values: (r) => frozen(slice(r, 0)),
  periodValues: (r) => frozen({ found: flagAt(r, 0), start: r.f[1], period: r.f[2], values: frozen(slice(r, 3)) }),
  period: (r) => frozen({ start: r.f[0], period: r.f[1] }),
  options: (r) => frozen({
    left: r.f[0] === 1 ? dyadicAt(r, 2) : null,
    right: r.f[1] === 1 ? dyadicAt(r, 4) : null,
  }),
  thermograph: (r) => {
    const nl = r.f[4];
    const nr = r.f[5];
    return frozen({
      mast: dyadicAt(r, 0),
      temperature: dyadicAt(r, 2),
      left_wall: wall(r, 6, nl),
      right_wall: wall(r, 6 + 4 * nl, nr),
    });
  },
  pair: (r) => frozen({ a: r.u[0], b: r.u[1] }),
  pairMove: (r) => frozen({ found: flagAt(r, 0), a: r.u[1], b: r.u[2] }),
};

/** @param {WebAssembly.Memory} memory @param {number} address */
function cString(memory, address) {
  const bytes = new Uint8Array(memory.buffer, address);
  let end = 0;
  while (bytes[end] !== 0) end += 1;
  return new TextDecoder().decode(bytes.subarray(0, end));
}

/** File name of the module packaged next to this file (written by `wasm/build-npm.sh`). */
const PACKAGED_WASM = 'cgt.wasm';

/**
 * Reads the bytes of the module packaged next to this file.
 * In Node it reads the file; in a browser it fetches the URL.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  const proc = /** @type {{ process?: { versions?: { node?: string } } }} */ (globalThis).process;
  if (url.protocol === 'file:' && proc?.versions?.node !== undefined) {
    // Module names in variables: the lint tsconfig has no Node types.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const fs = /** @type {{ readFile: (path: string) => Promise<Uint8Array> }} */ (await import(fsName));
    const nodeUrl = /** @type {{ fileURLToPath: (url: URL) => string }} */ (await import(urlName));
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Loads the module. With no argument it loads the `.wasm` file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{ version: string, exports: WebAssembly.Exports, functionNames: string[], f64: object }>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const module = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(/** @type {BufferSource} */ (source));
  const instance = await WebAssembly.instantiate(module, {});
  const x = /** @type {SlotExports} */ (instance.exports);
  const memory = x.memory;
  const count = x.rm_cgt_wasm_function_count();
  /** @type {string[]} */
  const functionNames = [];
  for (let i = 0; i < count; i += 1) functionNames.push(cString(memory, x.rm_cgt_wasm_function_name(i)));
  const version = cString(memory, x.rm_cgt_wasm_version());

  /** @param {number} status */
  const fail = (status) => {
    const base = x.rm_cgt_wasm_error_ptr();
    const bytes = new Uint8Array(memory.buffer);
    /** @param {number} at @param {number} len */
    const text = (at, len) => {
      let end = at;
      while (end < at + len && bytes[end] !== 0) end += 1;
      return new TextDecoder().decode(bytes.subarray(at, end));
    };
    return new CgtError(
      status,
      cString(memory, x.rm_cgt_wasm_status_name(status & 255 || status)),
      text(base + DETAIL_FIELD, 32),
      text(base + DETAIL_REASON, 128),
    );
  };

  /** @param {string} name @param {Slot[]} args */
  const call = (name, args = []) => {
    const number = functionNames.indexOf(name);
    if (number < 0) throw bad(`unknown function name: ${name}`);
    const slots = args;
    const ptr = x.rm_cgt_wasm_args(slots.length);
    if (ptr === 0 && slots.length > 0) throw bad('the argument list is too large');
    // Views are made after each export call: the memory can grow.
    const f = new Float64Array(memory.buffer, ptr, slots.length);
    const u = new BigUint64Array(memory.buffer, ptr, slots.length);
    slots.forEach((s, i) => {
      if ('b' in s) u[i] = s.b;
      else f[i] = s.f;
    });
    const status = x.rm_cgt_wasm_call(number);
    if (status !== 0) throw fail(status);
    const len = x.rm_cgt_wasm_result_len();
    const at = x.rm_cgt_wasm_result_ptr();
    return { f: new Float64Array(memory.buffer, at, len), u: new BigUint64Array(memory.buffer, at, len) };
  };

  /** @type {import('./cgt.d.ts').Precision & Record<string, (...values: never[]) => unknown>} */
  const f64 = {
    /** @param {string} name @param {(number | bigint)[]} args */
    call(name, args = []) {
      const w = new Writer();
      for (const v of args) (typeof v === 'bigint' ? w.u64(v) : w.num(v));
      return call(name, w.slots).f.slice();
    },
  };

  for (const [member, name, params, result] of TABLE) {
    const kinds = params.map((p) => p.split(':')[1]);
    /** @param {unknown[]} values */
    f64[member] = (...values) => {
      if (!functionNames.includes(name)) throw bad(`unknown function name: ${name}`);
      const w = new Writer();
      kinds.forEach((kind, i) => {
        if (kind.endsWith('[]')) {
          const rest = values[i];
          if (!Array.isArray(rest)) throw bad('a list is needed');
          for (const v of rest) w.one(kind.slice(0, -2), v);
        } else {
          w.one(kind, values[i]);
        }
      });
      return DECODERS[result](call(name, w.slots));
    };
  }
  Object.defineProperty(f64, 'call', { enumerable: false });

  return { version, exports: x, functionNames, f64 };
}
