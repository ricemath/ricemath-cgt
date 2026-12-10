// Packs wasm/js with npm, installs the tarball offline into a temporary folder and checks that
// `load()` with no argument and `load(bytes)` both work from the installed @ricemath/cgt.
// Run: node --test wasm/tests/package.mjs [fixture_results.tsv]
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
const pkg = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
const work = mkdtempSync(join(tmpdir(), 'ricemath-cgt-npm-'));
after(() => rmSync(work, { recursive: true, force: true }));

test('package.json is publishable and matches the crate version', () => {
  assert.equal(pkg.name, '@ricemath/cgt');
  assert.equal('private' in pkg, false);
  const crate = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m);
  assert.equal(pkg.version, crate?.[1]);
  for (const f of ['cgt.js', 'cgt.d.ts', 'cgt.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(pkg.files.includes(f), `files lists ${f}`);
  }
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('package.json names the repository in the root Cargo.toml', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = cargo.match(/^repository\s*=\s*"([^"]+)"/m)?.[1];
  assert.ok(repo, 'root Cargo.toml has a repository field');
  assert.equal(pkg.repository?.url, `git+${repo}.git`, 'repository.url must equal "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage?.startsWith(repo), 'homepage must start with the Cargo.toml repository');
  assert.ok(pkg.bugs?.url?.startsWith(repo), 'bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'keywords must be a non-empty list');
  const crate = cargo.match(/^version\s*=\s*"([^"]+)"/m);
  assert.equal(pkg.version, crate?.[1], 'version must equal the Cargo.toml version');
});

test('build-npm.sh writes the module and licence files, all git-ignored', () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  const copied = ['cgt.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
  for (const f of copied) assert.ok(existsSync(join(pkgDir, f)), `wasm/js/${f} exists`);
  assert.ok(WebAssembly.validate(readFileSync(join(pkgDir, 'cgt.wasm'))), 'cgt.wasm is a valid module');
  const ignored = run('git', ['check-ignore', ...copied.map((f) => `wasm/js/${f}`)], root).trim().split('\n');
  assert.equal(ignored.length, copied.length, 'every copied file is git-ignored');
});

test('npm pack tarball installs offline; load() and load(bytes) give the recorded results', () => {
  const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], pkgDir));
  const listed = packed.files.map((f) => f.path).sort();
  console.log(`npm pack files: ${listed.join(' ')}`);
  assert.ok(listed.includes('cgt.wasm'), 'tarball holds cgt.wasm');
  const allowed = new Set([...pkg.files, 'package.json']);
  for (const f of listed) assert.ok(allowed.has(f), `${f} is in the "files" list`);
  const unpacked = join(work, 'unpacked');
  mkdirSync(unpacked);
  run('tar', ['-xzf', join(work, packed.filename), '-C', unpacked], work);
  for (const f of listed) {
    const text = readFileSync(join(unpacked, 'package', f), 'latin1');
    assert.ok(!text.includes('ricemath-cgt-rust'), `tarball file ${f} must not contain "ricemath-cgt-rust"`);
  }

  const app = join(work, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);

  let fixture = process.argv[2] ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
  if (!existsSync(fixture)) {
    fixture = join(work, 'fixture_results.tsv');
    writeFileSync(fixture, run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-cgt-wasm', '--example', 'fixture_results'], root));
  }
  // Recorded results: the first successful R row of the native stream.
  const row = readFileSync(fixture, 'utf8').split('\n').map((l) => l.split('\t'))
    .find((c) => c[0] === 'R' && c[6] === '0' && c[4] !== '-');
  assert.ok(row, 'fixture has a successful row');
  const [, , name, , args, result] = row;

  // The check runs inside the temporary folder, so `@ricemath/cgt` resolves to the installed tarball.
  const script = `
import { readFileSync } from 'node:fs';
import { load } from '@ricemath/cgt';
const bits = (m) => {
  const out = m.f64.call(${JSON.stringify(name)}, ${JSON.stringify(args)}.split(',').map((x) => BigInt('0x' + x)));
  return Array.from(new BigUint64Array(out.buffer, out.byteOffset, out.length), (x) => x.toString(16).padStart(16, '0')).join(',');
};
const where = import.meta.resolve('@ricemath/cgt');
const wasm = readFileSync(new URL('cgt.wasm', where));
const a = await load();
const b = await load(wasm);
const c = await load(await WebAssembly.compile(wasm));
console.log(JSON.stringify({ where, version: a.version, none: bits(a), bytes: bits(b), module: bits(c) }));
`;
  writeFileSync(join(app, 'check.mjs'), script);
  const got = JSON.parse(run(process.execPath, ['check.mjs'], app));
  assert.ok(got.where.startsWith(new URL(`file://${app}/node_modules/@ricemath/cgt/`).href), `resolved ${got.where}`);
  assert.equal(got.version, pkg.version);
  assert.equal(got.none, result, `load() ${name}(${args})`);
  assert.equal(got.bytes, result, `load(bytes) ${name}(${args})`);
  assert.equal(got.module, result, `load(module) ${name}(${args})`);
});
