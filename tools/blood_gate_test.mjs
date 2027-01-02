// Given isolated inputs, exercise the Blood gate without invoking the compiler.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const started = performance.now();
const repo = resolve(import.meta.dirname, '..');
const read = (name) => readFileSync(join(repo, name), 'utf8');
const run = (cmd, args, options = {}) => spawnSync(cmd, args, { encoding: 'utf8', timeout: 55000, ...options });
const checker = join(repo, 'tools/check_blood.py');
const check = (root) => run('python3', ['-I', checker, '--root', root]);
const temp = mkdtempSync(join(tmpdir(), 'cgt-blood-gate-'));
let assertions = 0;
function ok(condition, message) { assert.ok(condition, message); assertions += 1; }
try {
  // Given native manifests, when each violation is introduced, then the checker names its file.
  const root = join(temp, 'native');
  mkdirSync(root);
  cpSync(join(repo, 'blood'), join(root, 'blood'), { recursive: true, filter: (p) => !p.split('/').includes('.blood') });
  for (const name of ['Cargo.toml', '.gitignore']) writeFileSync(join(root, name), read(name));
  ok(check(root).status === 0, 'unchanged native package');
  const mutations = [
    ['blood/cgt/package.blood', (s) => s.replace('0.1.2', '9.9.9')],
    ['blood/cgt/package.blood', (s) => s.replace('caps: []', 'caps: [.Fs]')],
    ['blood/cgt/package.blood', (s) => s.replace('caps: []', '')],
    ['blood/cgt/package.blood', (s) => s.replace('caps:', 'deps: [] caps:')],
    ['blood/cgt/package.blood', (s) => s.replace('caps:', 'test_deps: [] caps:')],
    ...['cgt', 'check', 'example'].map((m) => [`blood/${m}/package.blood`, (s) => s.replace('Package {', 'Package { ffi: []')]),
    ['blood/workspace.blood', (s) => s.replace(', toolchain: "0.0.25"', '')],
    ['blood/workspace.blood', (s) => s.replace('0.0.25', '0.0.24')],
    ['blood/workspace.blood', (s) => s.replace('"check"', '"other"')],
    ['blood/check/package.blood', (s) => s.replace('.Env, .Fs, .Stdio', '.Stdio')],
    ['blood/cgt/nim.blood', (s) => `${s}\nextern fn foreign()\n`],
    ['blood/example/example.blood', (s) => `${s}\nextern fn foreign()\n`],
    ['blood/check/check.blood', (s) => `${s}\nextern service foreign\n`],
    ['blood/cgt/nim.blood', (s) => `${s}\nneeds { std.sys.Fs }\n`],
    ...'exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 sinh cosh tanh cbrt hypot erf erfc'.split(' ').map((f) => ['blood/cgt/nim_tests.blood', (s) => `${s}\nstd.math.${f} (1)\n`]),
    ['blood/cgt/nim.blood', (s) => `${s}\nsin(1)\n`],
    ['blood/cgt/nim.blood', (s) => s + '\nlet text = "${std.math.sin(1)}"\n'],
    ['blood/cgt/nim.blood', (s) => s + '\nlet text = "${std.sys.Fs.read_text("input")}"\n'],
  ];
  for (const [file, mutate] of mutations) {
    const path = join(root, file), original = readFileSync(path, 'utf8');
    writeFileSync(path, mutate(original));
    const result = check(root);
    ok(result.status !== 0 && `${result.stdout}${result.stderr}`.includes(file), `reject ${file}: ${result.stdout}${result.stderr}`);
    writeFileSync(path, original);
  }
  // Given a public name of src/ with no twin and no line entry, then the check names it.
  mkdirSync(join(root, 'src'));
  writeFileSync(join(root, 'src/x.rs'), 'pub fn nim_product_extra() {}\n');
  const names = run('python3', ['-I', checker, '--root', root, '--names']);
  ok(names.status !== 0 && `${names.stdout}${names.stderr}`.includes('nim_product_extra'), `names check: ${names.stdout}${names.stderr}`);
  const page = join(root, 'blood/README.md'), pageText = readFileSync(page, 'utf8');
  writeFileSync(page, pageText.replace('Not in this language:', 'Not in this language: nim_product_extra'));
  ok(run('python3', ['-I', checker, '--root', root, '--names']).status === 0, 'name on the page line passes');
  writeFileSync(page, pageText);
  // Given a gate step that links a library, then the check fails.
  const linked = join(temp, 'linked.sh');
  writeFileSync(linked, 'gcc -o x y.c -lricemath_cgt_capi\nexport LD_LIBRARY_PATH=target\n');
  ok(run('python3', ['-I', checker, '--script', linked]).status !== 0, 'linking step fails');
  const source = join(root, 'blood/cgt/nim.blood');
  writeFileSync(source, `${read('blood/cgt/nim.blood')}\n// extern fn std.sys.Fs std.math.sin(1) ffi\n/* extern service /* nested */ std.sys.Fs */\n`);
  ok(check(root).status === 0, 'comment-only markers');

  // Given current output, when counters are missing, cached or nonzero, then freshness fails.
  // The declared count comes from the sources, so adding a test never breaks this self-test.
  const N = run('python3', ['-I', checker], { cwd: repo }).stdout.trim();
  ok(/^[1-9][0-9]*$/.test(N), `declared test count: ${N}`);
  const summary = (s, count = N) => run('python3', ['-I', checker, '--test-count', count], { input: s });
  const good = `picked=${N} executed=${N} passed=${N} failed=0 skipped=0 refused=0`;
  ok(summary(good).status === 0, 'fresh counters');
  for (const bad of ['', good.replace(`executed=${N}`, `executed=0 cached=${N}`), good.replace(`passed=${N}`, 'passed=42'), good.replace('failed=0', 'failed=1'), good.replace('skipped=0', 'skipped=1'), good.replace('refused=0', 'refused=1'), good.replace(`picked=${N}`, 'picked=x'), `${good} picked=${N}`, `${good} cached=1`]) {
    ok(summary(bad).status !== 0, `reject counters: ${bad}`);
  }
  ok(summary(good, '0').status !== 0, 'positive declared count');

  // Given a gate part and fake tools, when it runs twice, then work and summaries are fresh.
  const gate = join(temp, 'gate');
  mkdirSync(join(gate, 'tools'), { recursive: true });
  cpSync(join(repo, 'blood'), join(gate, 'blood'), { recursive: true, filter: (p) => !p.split('/').includes('.blood') });
  for (const name of ['Cargo.toml', '.gitignore', 'tools/check_blood.py', 'tools/gate_scope.py', 'tools/gate.d/80-blood.sh']) {
    if (name.includes('gate.d')) mkdirSync(join(gate, 'tools/gate.d'), { recursive: true });
    writeFileSync(join(gate, name), read(name));
  }
  cpSync(join(repo, 'src'), join(gate, 'src'), { recursive: true });
  const bin = join(temp, 'bin'); mkdirSync(bin);
  for (const name of ['python3', 'nice']) {
    const found = run('/bin/bash', ['-c', `command -v ${name}`]).stdout.trim();
    symlinkSync(found, join(bin, name));
  }
  writeFileSync(join(bin, 'cargo'), '#!/bin/sh\nprintf "nim_product\\t2;3\\t1\\n"\n', { mode: 0o755 });
  const functions = ['step', 'fail', 'check_tools', 'require_tool'].map((name) => {
    const first = read('tools/gate.sh').split('\n').find((l) => l.startsWith(`${name}()`));
    return first.endsWith('}') ? first : read('tools/gate.sh').match(new RegExp(`^${name}\\(\\) \\{[^]*?^\\}`, 'm'))[0];
  }).join('\n');
  const script = `set -euo pipefail\n${functions}\n${read('tools/gate.d/80-blood.sh').replace('node tools/blood_gate_test.mjs', '')}`;
  const execute = (extra = {}) => run('/bin/bash', ['-c', script], { cwd: gate, env: { ...process.env, BASH_ENV: "/dev/null", ENV: "/dev/null", PATH: bin, ...extra } });
  const missing = execute();
  ok(missing.status !== 0 && /MISSING TOOL: blood/.test(missing.stderr) && !/skipped|passed|compared lines:/.test(missing.stdout), `missing compiler fails: ${missing.stdout}${missing.stderr}`);
  // A mock compiler validates the invocation constraints; only the gate invokes it.
  writeFileSync(join(bin, 'blood'), `#!/bin/bash
set -eu
[[ "$BLOOD_TOOLCHAIN_AUTO" == 0 && "$BLOOD_OFFLINE" == 1 && "$(ulimit -v)" == 8388608 && "$PWD" == */target/blood/work ]]
case "$1" in
check) [[ ! -e stale && ! -d .blood ]]; mkdir .blood ;;
test) echo "\${SUMMARY:-picked=${N} executed=${N} passed=${N} failed=0 skipped=0 refused=0}" ;;
lint) : ;;
build) if [[ "$2" == example.main && "$3" == -o ]]; then printf '%s' '#!/bin/bash
echo "nim product of 5 and 6: 8"
echo "winning move: heap 0 to size 1"
echo "error: invalid input a: the nimber 0 has no inverse"
' > "$4"; chmod +x "$4"; exit 0; fi; [[ "$2" == check.main && "$3" == -o ]]; printf '%s' '#!/bin/bash
if [[ "$1" == *table.tsv ]]; then echo "compared lines: 1"; exit 0; fi
case "\${REPLAY_MODE:-reject}:$1" in
*-accept:*\${REPLAY_MODE%-accept}.tsv) exit 0 ;;
*-unrelated:*\${REPLAY_MODE%-unrelated}.tsv) echo "unrelated error"; exit 1 ;;
*) echo "ERROR: the Blood functions and the table differ"; exit 1 ;;
esac
' > "$4"; chmod +x "$4" ;;
*) exit 1 ;;
esac
`, { mode: 0o755 });
  // Only these utilities are needed by the fake compiler, not by the real gate.
  for (const name of ['mkdir', 'chmod']) symlinkSync(`/bin/${name}`, join(bin, name));
  for (let i = 0; i < 2; i += 1) {
    const result = execute();
    ok(result.status === 0 && /compared lines: 1/.test(result.stdout), `fresh gate ${i}: ${result.stdout}${result.stderr}`);
    writeFileSync(join(gate, 'target/blood/work/stale'), 'stale');
  }
  for (const mutation of ['removed', 'duplicate', 'bit']) {
    for (const outcome of ['accept', 'unrelated']) {
      const mode = `${mutation}-${outcome}`;
      const result = execute({ REPLAY_MODE: mode });
      const diagnostic = outcome === 'accept' ? `Blood replay accepted ${mutation} mutation` : `Blood replay ${mutation} failed without the comparison diagnostic`;
      ok(result.status !== 0 && result.stderr.includes(diagnostic), `reject negative replay ${mode}: ${result.stdout}${result.stderr}`);
    }
  }
  ok(execute({ SUMMARY: good.replace(`executed=${N}`, `executed=0 cached=${N}`) }).status !== 0, 'gate rejects cached run');

  // Given the scope and gate, when inspected, then Blood follows languages and precedes pages.
  const scope = read('tools/gate_scope.py');
  ok(scope.includes('"blood": (r"Blood", ("blood/",), ("blood",)),') , 'Blood scope mapping');
  const gateText = read('tools/gate.sh');
  const parts = readdirSync(join(repo, 'tools/gate.d')).filter((p) => p.endsWith('.sh')).sort();
  const titles = [gateText, ...parts.map((p) => read(`tools/gate.d/${p}`))].join('\n');
  ok((titles.match(/^step "Blood/gm) ?? []).length === 1, 'exactly one Blood step');
  ok(parts.at(-1) === '80-blood.sh', 'Blood follows the last language part');
  ok(read('CHANGELOG.d/blood-gate.md').startsWith('- '), 'Blood change-log part');
  ok(gateText.indexOf('for part in tools/gate.d/') > gateText.indexOf('step "Visual Basic'), 'parts follow main language steps');
  ok(gateText.indexOf('for part in tools/gate.d/') < gateText.indexOf('step "User pages:'), 'parts precede pages');
  const seconds = (performance.now() - started) / 1000;
  ok(seconds < 60, 'acceptance checks finish under one minute');
  console.log(`blood gate acceptance: ${assertions} checks passed in ${seconds.toFixed(2)}s`);
} finally {
  rmSync(temp, { recursive: true, force: true });
}
