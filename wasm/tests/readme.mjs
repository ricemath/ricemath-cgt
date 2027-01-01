// Checks wasm/js/README.md (the npm page): the first Node example runs on the built package and prints
// the output that its comments give; the sections are in order; every link is absolute https.
// Run: node --test wasm/tests/readme.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { format } from 'node:util';
import { fileURLToPath } from 'node:url';
import { after, test } from 'node:test';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const env = { ...process.env, PATH: `${join(homedir(), '.cargo', 'bin')}:${process.env.PATH ?? ''}` };
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
const readme = readFileSync(join(pkgDir, 'README.md'), 'utf8');
const work = mkdtempSync(join(tmpdir(), 'ricemath-cgt-readme-'));
after(() => rmSync(work, { recursive: true, force: true }));

const SECTIONS = [
  '# @ricemath/cgt, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
];

// Throws an error that names the line when a line names the old repository.
function checkOldName(text) {
  text.split('\n').forEach((line, i) => {
    assert.ok(!line.includes('ricemath-cgt-rust'), `line ${i + 1} names ricemath-cgt-rust: ${line}`);
  });
}

// Throws an error that names the line when a link does not start with https://.
function checkLinks(text) {
  text.split('\n').forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)\s]*)\)|<([a-z][a-z0-9+.-]*:[^>\s]*)>|\b(?:https?|ftp|file):\/\/\S*/gi)) {
      const url = m[1] ?? m[2] ?? m[0];
      assert.ok(url.startsWith('https://') || url.startsWith('#'), `line ${i + 1} has a link that does not start with https://: ${url}`);
    }
  });
}

test('sections are in the order of the row', () => {
  // Ignore lines inside code blocks: a shell comment starts with "#".
  const outside = [];
  let fenced = false;
  for (const l of readme.split('\n')) {
    if (l.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(l)) outside.push(l);
  }
  assert.deepEqual(outside, SECTIONS);
});

test('every link starts with https://', () => {
  checkLinks(readme);
  assert.throws(() => checkLinks('See [x](docs/wasm.md).'), /line 1/);
  assert.ok(/https:\/\/github\.com\/ricemath\/ricemath-cgt\/blob\/main\/docs\/wasm\.md/.test(readme));
});

test('no line names ricemath-cgt-rust, and the check names the line', () => {
  checkOldName(readme);
  assert.throws(() => checkOldName('a\nb ricemath-cgt-rust\nc'), /line 2 names ricemath-cgt-rust/);
});

test('the Node quick start programs run on the built package and print the expected output', () => {
  const section = readme.split('\n## Quick start\n')[1]?.split('\n### Browser\n')[0];
  assert.ok(section, 'README has the section Quick start with a Node part before the Browser part');
  const blocks = [...section.matchAll(/```js\n([\s\S]*?)\n```/g)].map((m) => m[1]);
  assert.equal(blocks.length, 2, 'one program that gets a result and one that shows an error');

  if (!existsSync(join(pkgDir, 'cgt.wasm'))) run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], pkgDir));
  const app = join(work, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);
  blocks.forEach((code, i) => {
    const expected = code.split('\n').flatMap((l) => {
      const c = l.match(/console\.log\(.*\);\s*\/\/ (.*)$/);
      return c ? [c[1]] : [];
    });
    assert.ok(expected.length >= 2, 'the example gives expected output in comments');
    writeFileSync(join(app, `example${i}.mjs`), `${code}\n`);
    const got = run(process.execPath, [`example${i}.mjs`], app).trimEnd().split('\n');
    assert.deepEqual(got, expected);
  });
});

test('each function example runs on the built module and prints the text block after it', async () => {
  const wasmPath = join(root, 'target', 'wasm', 'ricemath_cgt_wasm.wasm');
  const { load } = await import(new URL('../js/cgt.js', import.meta.url));
  const { f64 } = await load(readFileSync(wasmPath));
  const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
  const functions = readme.split('\n## Functions\n')[1].split('\n## Errors\n')[0];
  const pairs = [...functions.matchAll(/```js\n([\s\S]*?)\n```\n\n```text\n([\s\S]*?)\n```/g)];
  const dts = readFileSync(join(pkgDir, 'cgt.d.ts'), 'utf8');
  const declared = [...dts.matchAll(/^  (\w+)\([^)]*\): [^;]+;$/gm)].map((m) => m[1]);
  assert.equal(pairs.length, declared.length, 'one example for each function in cgt.d.ts');
  for (const name of declared) assert.ok(functions.includes(`\n### ${name}\n`), `a section for ${name}`);
  for (const [, code, expected] of pairs) {
    const out = [];
    await new AsyncFunction('f64', 'console', code)(f64, { log: (...a) => out.push(format(...a)) });
    assert.equal(out.join('\n'), expected, code);
  }
});

// The exact-only binding must be revisited when the shared index enables a form.
test('Given the number-form index, When coverage runs, Then every disabled form has a page reason', async () => {
  const index = readFileSync(join(root, 'docs', 'number-forms.tsv'), 'utf8').trimEnd().split('\n');
  const columns = index.shift().split('\t');
  const forms = ['f64', 'f32', 'uncertain', 'ratio', 'integer'];
  for (const form of forms) assert.ok(columns.includes(form), `index column ${form}`);
  const { load } = await import(new URL('../js/cgt.js', import.meta.url));
  const { f64, functionNames } = await load(readFileSync(join(root, 'target', 'wasm', 'ricemath_cgt_wasm.wasm')));
  const indexed = [];
  for (const line of index) {
    const row = line.split('\t');
    assert.equal(row.length, columns.length, 'complete index row');
    const name = row[columns.indexOf('function')];
    indexed.push(name);
    const member = name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
    assert.equal(typeof f64[member], 'function', `plain JavaScript function ${name}`);
    for (const form of forms) {
      assert.equal(row[columns.indexOf(form)], '-', `${name}: ${form} now needs JavaScript support or a documented technical exception`);
    }
    assert.ok(row[columns.indexOf('reason')].trim(), `${name} has a technical reason`);
    assert.equal(`${member}F32` in f64, false, `${name}: disabled F32`);
    assert.equal(`${member}Ratio` in f64, false, `${name}: disabled Ratio`);
  }
  assert.deepEqual(indexed.sort(), [...functionNames].sort(), 'index covers every module function');
  const section = readme.split('\n## Number types\n')[1]?.split('\n## Accuracy\n')[0];
  assert.ok(section, 'Number types section');
  assert.match(section, /All functions use only their existing exact forms/);
  assert.match(section, /no `nameF32`, `nameRatio` or separate integer wrappers/);
  assert.match(section, /docs\/number-forms\.tsv/);
});

test('Given the Number types example, When it runs, Then its exact outputs match the page', async () => {
  const section = readme.split('\n## Number types\n')[1].split('\n## Accuracy\n')[0];
  const pairs = [...section.matchAll(/```js\n([\s\S]*?)\n```\n\n```text\n([\s\S]*?)\n```/g)];
  assert.equal(pairs.length, 1, 'one runnable example with expected output');
  const { load } = await import(new URL('../js/cgt.js', import.meta.url));
  const { f64 } = await load(readFileSync(join(root, 'target', 'wasm', 'ricemath_cgt_wasm.wasm')));
  const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
  const [, code, expected] = pairs[0];
  const out = [];
  await new AsyncFunction('f64', 'console', code)(f64, { log: (...a) => out.push(format(...a)) });
  assert.equal(out.join('\n'), expected);
});

test('Given exact inputs, When unsafe numbers or ratio objects arrive, Then they cannot silently round', async () => {
  const { load, CgtError } = await import(new URL('../js/cgt.js', import.meta.url));
  const { f64 } = await load(readFileSync(join(root, 'target', 'wasm', 'ricemath_cgt_wasm.wasm')));
  const large = (1n << 53n) + 1n;
  assert.equal(f64.nimProduct(large, 1n), large, 'bigint stays exact above the safe-number limit');
  for (const input of [Number(large), { num: large, den: 1n }, { num: 1n, den: 0n }, 2 ** 128]) {
    assert.throws(() => f64.nimProduct(input, 1n), (e) => e instanceof CgtError && e.code === 'bad_call');
  }
  assert.equal(f64.nimProduct128(1n << 128n - 1n, 1n), 1n << 128n - 1n, 'large exact integers are not f32 values');
});
