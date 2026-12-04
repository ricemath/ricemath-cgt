import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const tools = ['c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function runGate(t, { missing, target, rustupFails, module, component, workflow, jsMissing } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'cgt-gate-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  mkdirSync(join(root, 'tools'));
  mkdirSync(join(root, '.github/workflows'), { recursive: true });
  copyFileSync(new URL('../../tools/gate.sh', import.meta.url), join(root, 'tools/gate.sh'));
  if (workflow !== undefined) writeFileSync(join(root, '.github/workflows/ci.yml'), workflow);
  const js = join(root, '.local/share/ricemath-js-tools/node_modules');
  for (const pkg of ['@types/node', 'typescript-eslint']) {
    if (pkg !== jsMissing) mkdirSync(join(js, pkg), { recursive: true });
  }
  const stub = (name, body) => {
    const file = join(bin, name);
    writeFileSync(file, `#!/bin/bash\n${body}\n`);
    chmodSync(file, 0o755);
  };
  for (const tool of [...tools, 'eslint', 'prettier']) {
    if (tool === missing) continue;
    let body = 'exit 0';
    if (tool === 'rustup') body = rustupFails ? 'exit 9' :
      `printf '%s\\n' ${targets.filter((name) => name !== target).join(' ')}`;
    if (tool === 'cargo') body = `if [[ "$2" == --version ]]; then
  [[ "$1" != '${component ?? ''}' ]]; exit $?
fi
echo 'unexpected cargo invocation' >&2
exit 73`;
    if (tool === 'perl' && module === 'Test2::V0') body = 'exit 1';
    if (tool === 'python3' && module === 'pytest') body = 'exit 1';
    stub(tool, body);
  }
  // The gate resolves its own directory before checking prerequisites.
  stub('dirname', 'printf "%s\\n" "${1%/*}"');
  const result = spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
    env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 2000,
  });
  assert.ifError(result.error);
  return { ...result, output: result.stdout + result.stderr };
}

function rejects(result, message) {
  assert.equal(result.status, 1, result.output);
  assert.ok(result.output.includes(`gate: ERROR: ${message}`), result.output);
  assert.doesNotMatch(result.output, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, (t) => {
    rejects(runGate(t, { missing: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, (t) => {
    rejects(runGate(t, { target }), `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('rustup failure is reported', (t) => {
  rejects(runGate(t, { rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['Test2::V0', 'pytest']) {
  test(`missing module ${module} fails before cargo`, (t) => {
    rejects(runGate(t, { module }), `required ${module === 'pytest' ? 'Python' : 'Perl'} module ${module} is missing`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`missing cargo ${component} component fails`, (t) => {
    rejects(runGate(t, { component }), `required Rust component ${component === 'fmt' ? 'rustfmt' : 'clippy'} is missing`);
  });
}
for (const missing of ['eslint', 'prettier']) {
  test(`missing Office.js tool ${missing} fails`, (t) => {
    rejects(runGate(t, { missing }), `required tool ${missing} is not installed`);
  });
}
for (const jsMissing of ['@types/node', 'typescript-eslint']) {
  test(`missing Office.js package ${jsMissing} fails`, (t) => {
    rejects(runGate(t, { jsMissing }), `required Office.js package ${jsMissing} is missing`);
  });
}
test('unpinned workflow action fails', (t) => {
  rejects(runGate(t, { workflow: 'steps:\n  - uses: actions/checkout@v4\n' }),
    'workflow action must be pinned by full commit hash');
});
for (const workflow of [undefined, `steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`]) {
  test(`workflow pin check accepts ${workflow ? 'full hash' : 'no workflow'}`, (t) => {
    const result = runGate(t, { workflow });
    assert.equal(result.status, 73, result.output);
    assert.match(result.output, /workflow actions are pinned by full commit hash/);
    assert.match(result.output, /unexpected cargo invocation/);
    assert.doesNotMatch(result.output, /gate: ERROR:|SKIPPED|GATE GREEN/);
  });
}

test('gate shell syntax is valid', () => {
  const result = spawnSync('/bin/bash', ['-n', new URL('../../tools/gate.sh', import.meta.url).pathname], {
    encoding: 'utf8', timeout: 2000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

test('XLL harness receives an absolute Windows library path, including spaces', (t) => {
  const root = mkdtempSync(join(tmpdir(), 'cgt xll-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'bin'));
  mkdirSync(join(root, 'target/xll'), { recursive: true });
  for (const [tool, body] of [['cargo', 'exit 0'], ['wine', 'printf "%s\\n" "$@"']]) {
    const file = join(root, 'bin', tool);
    writeFileSync(file, `#!/bin/bash\n${body}\n`);
    chmodSync(file, 0o755);
  }
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  const script = gate.slice(gate.indexOf('step "XLL: UDF harness under wine"'));
  const result = spawnSync('/bin/bash', ['-c', `step() { :; }; J='-j 2'; ${script}`], {
    cwd: root, env: { ...process.env, PATH: `${join(root, 'bin')}:${process.env.PATH}` },
    encoding: 'utf8', timeout: 2000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.split('\n')[1], `Z:${root.replaceAll('/', '\\')}\\target\\xll\\ricemath_cgt.xll`);
});

test('XLL link flags keep GCC unwinding runtime inside the DLL', (t) => {
  const root = mkdtempSync(join(tmpdir(), 'cgt-xll-link-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const source = join(root, 'unwind.c');
  const library = join(root, 'unwind.dll');
  writeFileSync(source, '#include <unwind.h>\n__declspec(dllexport) void resume(struct _Unwind_Exception *error);\nvoid resume(struct _Unwind_Exception *error) { _Unwind_Resume(error); }\n');
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  const flags = gate.match(/^XLL_FLAGS="([^"]+)"/m)?.[1];
  assert.ok(flags);
  const build = spawnSync('x86_64-w64-mingw32-gcc', [...flags.split(' '), '-shared', source, '-o', library], {
    encoding: 'utf8', timeout: 10000,
  });
  assert.ifError(build.error);
  assert.equal(build.status, 0, build.stderr);
  const symbols = spawnSync('nm', ['-g', library], { encoding: 'utf8', timeout: 2000 });
  assert.ifError(symbols.error);
  assert.equal(symbols.status, 0, symbols.stderr);
  assert.doesNotMatch(symbols.stdout, /libgcc_s_.*_dll/);
});

test('only absent repository files can skip checks', () => {
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.equal(skips.length, 5);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (no C files|no JavaScript files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present)/);
  }
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|\bxll_ready\b|CGO_ENABLED=0 go test/);
  assert.equal(gate.match(/rustup target list/g)?.length, 1);
});

for (const action of ['actions/checkout@' + 'a'.repeat(39) + ' # v4',
  'actions/checkout@' + 'a'.repeat(41) + ' # v4',
  'actions/checkout@' + 'g'.repeat(40) + ' # v4',
  'actions/checkout@' + 'a'.repeat(40)]) {
  test(`invalid workflow pin ${action} fails`, (t) => {
    rejects(runGate(t, { workflow: `steps:\n  - uses: ${action}\n` }),
      'workflow action must be pinned by full commit hash');
  });
}
