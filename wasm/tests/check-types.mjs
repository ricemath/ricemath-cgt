// Checks declaration names against the live wrapper and module; no TypeScript dependency.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as wrapper from '../js/cgt.js';

const source = readFileSync(new URL('../js/cgt.js', import.meta.url), 'utf8');
const types = readFileSync(new URL('../js/cgt.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
const names = (text, pattern) => [...text.matchAll(pattern)].map((m) => m[1]).sort();
const exportsPattern = /^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gm;
assert.doesNotMatch(source, /\bexport\s*(?:\{|default\b|\*)/);
assert.doesNotMatch(types, /\bexport\s*(?:\{|default\b|\*)/);
assert.deepEqual(names(source, exportsPattern), Object.keys(wrapper).sort(), 'JavaScript exports');
assert.deepEqual(names(types, exportsPattern), Object.keys(wrapper).sort(), 'declaration exports');
const m = await wrapper.load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_cgt_wasm.wasm'));
const functions = types.match(/export interface Functions\s*\{([^}]+)\}/);
assert.ok(functions, 'Functions interface');
assert.deepEqual(names(functions[1], /^\s*(\w+)\s*\(/gm), Object.keys(m.f64).sort(), 'Functions members');
assert.equal('private' in pkg, false, 'package is publishable');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${Object.keys(wrapper).length} exports, ${Object.keys(m.f64).length} Functions members`);
