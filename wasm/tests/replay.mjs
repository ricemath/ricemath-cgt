// Replays the native R stream through the wrapper, comparing all slots including NaN payloads.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { CgtError, load } from '../js/cgt.js';

const module = await WebAssembly.compile(readFileSync(process.argv[3] ?? 'target/wasm/ricemath_cgt_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
const m = await load(module);
const lines = readFileSync(process.argv[2] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n');
const end = lines.pop();
assert.match(end ?? '', /^END \d+$/);
assert.equal(lines.length, Number(end.slice(4)), 'END count');
const seen = new Set();
let differences = 0;
const slots = (text) => {
  assert.match(text, /^(?:-|[0-9a-f]{16}(?:,[0-9a-f]{16})*)$/);
  return text === '-' ? [] : text.split(',').map((x) => BigInt(`0x${x}`));
};
for (const line of lines) {
  const [type, number, name, label, args, result, status, field, ...extra] = line.split('\t');
  assert.equal(type, 'R');
  assert.equal(extra.length, 0);
  assert.match(number, /^(0|[1-9][0-9]*)$/);
  assert.equal(m.functionNames[Number(number)], name, 'function number/name');
  seen.add(Number(number));
  const expected = slots(result);
  let actual = [], gotStatus = 0, gotField = '-';
  try {
    const out = m.f64.call(name, slots(args));
    actual = Array.from(new BigUint64Array(out.buffer, out.byteOffset, out.length));
  } catch (e) {
    if (!(e instanceof CgtError)) throw e;
    gotStatus = e.status;
    gotField = e.input || '-';
  }
  if (String(gotStatus) !== status || gotField !== field ||
      actual.length !== expected.length || actual.some((x, i) => x !== expected[i])) {
    differences += 1;
    if (differences <= 20) console.error(`${name} ${label}: status ${gotStatus}/${status}, field ${gotField}/${field}, bits ${actual.map(String)}/${expected.map(String)}`);
  }
}
assert.equal(seen.size, m.functionNames.length, 'every function number has a row');
assert.equal(differences, 0, 'fixture differences');
const rawBits = (name, args) => {
  const out = m.f64.call(name, args);
  return Array.from(new BigUint64Array(out.buffer, out.byteOffset, out.length));
};
assert.equal(m.f64.nimPower(16n, 3n), rawBits('nim_power', [16n, 3n])[0]);
assert.equal(m.f64.nimProduct128(1n << 100n, 255n),
  rawBits('nim_product_128', [0n, 1n << 36n, 255n, 0n]).reduce((lo, hi, i) => lo | (hi << BigInt(64 * i)), 0n));
const d = { numerator: -3n, exponent: 1 };
assert.equal(m.f64.birthday(d), rawBits('birthday', [BigInt.asUintN(64, d.numerator), d.exponent])[0]);
console.log(`wasm replay: ${lines.length} fixture rows with equal bits`);
