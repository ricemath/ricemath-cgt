// Checks wasm/js/README.md (the npm page): the first Node example runs on the built package and prints
// the output that its comments give; the sections are in order; every link is absolute https.
// Run: node --test wasm/tests/readme.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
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
  '# @ricemath/cgt', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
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
      assert.ok(url.startsWith('https://'), `line ${i + 1} has a link that does not start with https://: ${url}`);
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
  assert.ok(/https:\/\/github\.com\/ricemath\/ricemath-cgt\/blob\/HEAD\/docs\/wasm\.md/.test(readme));
});

test('no line names ricemath-cgt-rust, and the check names the line', () => {
  checkOldName(readme);
  assert.throws(() => checkOldName('a\nb ricemath-cgt-rust\nc'), /line 2 names ricemath-cgt-rust/);
});

test('the first Node example runs on the built package and prints the expected output', () => {
  const section = readme.split('\n## Example (Node)\n')[1]?.split('\n## ')[0];
  assert.ok(section, 'README has the section Example (Node)');
  const code = section.match(/```js\n([\s\S]*?)\n```/)?.[1];
  assert.ok(code, 'the section has a js block');
  const expected = code.split('\n').flatMap((l) => {
    const c = l.match(/console\.log\(.*\);\s*\/\/ (.*)$/);
    return c ? [c[1]] : [];
  });
  assert.ok(expected.length >= 2, 'the example gives expected output in comments');

  if (!existsSync(join(pkgDir, 'cgt.wasm'))) run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], pkgDir));
  const app = join(work, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);
  writeFileSync(join(app, 'example.mjs'), `${code}\n`);
  const got = run(process.execPath, ['example.mjs'], app).trimEnd().split('\n');
  assert.deepEqual(got, expected);
});
