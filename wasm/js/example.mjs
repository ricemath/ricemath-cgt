// Run from the repository root with the built .wasm path as the first argument.
import { readFileSync } from 'node:fs';
import { CgtError, load } from './cgt.js';

const { f64 } = await load(readFileSync(process.argv[2]));
console.log(`nimProduct: ${f64.nimProduct(2n, 3n)}`);
const value = f64.blueRedStringValue([true, false]);
console.log(`blueRedStringValue: numerator=${value.numerator} exponent=${value.exponent}`);
console.log(`birthday: ${f64.birthday({ numerator: 3n, exponent: 2 })}`);
console.log(`subtractionGrundy: ${f64.subtractionGrundy(8, [1, 2, 3]).join(',')}`);
const pair = f64.wythoffPair(10n);
console.log(`wythoffPair: ${pair.a},${pair.b}`);
try {
  f64.nimInverse(0n);
  throw new Error('nimInverse unexpectedly succeeded');
} catch (error) {
  if (!(error instanceof CgtError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
