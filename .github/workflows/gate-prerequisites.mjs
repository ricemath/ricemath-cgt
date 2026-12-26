import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const tools = ['c++', 'cargo', 'cc', 'cobc', 'clang-tidy', 'cppcheck', 'fpm', 'g++', 'gcc', 'gfortran', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc'];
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
    if (tool === 'cobc') body = "echo 'cobc (GnuCOBOL) 3.2.0'";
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
  assert.equal(skips.length, 10);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (gprbuild|gnatformat|gnatcheck|gnatprove|aunit|no C files|no JavaScript files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present)/);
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

function releaseFiles(t, change = () => {}) {
  const root = mkdtempSync(join(tmpdir(), 'cgt-release-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const files = Object.fromEntries(['CITATION.cff', '.zenodo.json'].map((name) =>
    [name, readFileSync(new URL(`../../${name}`, import.meta.url), 'utf8')]));
  change(files);
  for (const [name, text] of Object.entries(files)) writeFileSync(join(root, name), text);
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
  assert.ok(start >= 0, 'release metadata gate step exists');
  const end = gate.indexOf('\nstep ', start + 1);
  assert.ok(end > start, 'release metadata check is a separate gate step');
  const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail; step() { :; }; ${gate.slice(start, end)}`], {
    cwd: root, encoding: 'utf8', timeout: 2000,
  });
  assert.ifError(result.error);
  return result;
}

test('real release files pass with empty owner fields', (t) => {
  const result = releaseFiles(t);
  assert.equal(result.status, 0, result.stderr);
});

for (const field of ['doi', 'orcid', 'date-released']) {
  test(`CITATION.cff filled ${field} fails release check`, (t) => {
    const result = releaseFiles(t, (files) => { files['CITATION.cff'] += `\n${field}: "assigned"\n`; });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(field));
  });
}
for (const field of ['doi', 'publication_date', 'orcid']) {
  test(`.zenodo.json filled ${field} fails release check`, (t) => {
    const result = releaseFiles(t, (files) => {
      const metadata = JSON.parse(files['.zenodo.json']);
      if (field === 'orcid') metadata.creators.push({ name: 'Rice, Kevin J.', orcid: 'assigned' });
      else metadata[field] = 'assigned';
      files['.zenodo.json'] = JSON.stringify(metadata);
    });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(field));
  });
}
test('CITATION.cff explicitly empty owner fields pass', (t) => {
  const result = releaseFiles(t, (files) => {
    files['CITATION.cff'] += '\norcid: ""\ndoi: ""\ndate-released: ""\n';
  });
  assert.equal(result.status, 0, result.stderr);
});
for (const [name, from, to] of [
  ['.zenodo.json', 'ricemath-cgt', 'different-title'],
  ['.zenodo.json', 'MIT OR Apache-2.0', 'MIT'],
  ['CITATION.cff', 'MIT OR Apache-2.0', 'MIT'],
  ['CITATION.cff', 'cff-version: 1.2.0', 'cff-version: 1.1.0'],
  ['CITATION.cff', 'title: "ricemath-cgt"', ''],
  ['.zenodo.json', '{', 'invalid JSON'],
]) {
  test(`release check rejects ${name} changing ${from}`, (t) => {
    const result = releaseFiles(t, (files) => { files[name] = files[name].replace(from, to); });
    assert.equal(result.status, 1, result.stderr);
  });
}

test('CI runs the setup, prerequisite tests and gate with pinned actions', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04$/m);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  const actions = [...workflow.matchAll(/uses: (.+)/g)].map((match) => match[1]);
  assert.equal(actions.length, 3);
  for (const action of actions) assert.match(action, /^actions\/[\w-]+@[a-f0-9]{40} # v\d/);
  const setup = workflow.indexOf('run: bash .github/workflows/gate-setup.sh');
  const tests = workflow.indexOf('run: node --test .github/workflows/gate-prerequisites.mjs');
  const gate = workflow.indexOf('run: nice -n 10 tools/gate.sh');
  assert.ok(setup > 0 && tests > setup && gate > tests);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.match(workflow, /node-version: 22/);
  assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
});

test('CI setup provisions gate prerequisites before offline execution', (t) => {
  const root = mkdtempSync(join(tmpdir(), 'cgt-setup-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  // Stub installers to inspect provisioning without downloads or system changes.
  for (const tool of ['sudo', 'apt-get', 'rustup', 'npm', 'python3', 'go', 'cargo']) {
    const file = join(bin, tool);
    writeFileSync(file, tool === 'sudo' ? '#!/bin/bash\nexec "$@"\n' :
      '#!/bin/bash\nprintf "%s" "${0##*/}"; printf " %s" "$@"; printf "\\n"\n');
    chmodSync(file, 0o755);
  }
  const script = new URL('./gate-setup.sh', import.meta.url).pathname;
  const syntax = spawnSync('/bin/bash', ['-n', script], { encoding: 'utf8', timeout: 2000 });
  assert.equal(syntax.status, 0, syntax.stderr);
  const result = spawnSync('/bin/bash', [script], {
    env: { ...process.env, PATH: `${bin}:${process.env.PATH}`, RICEMATH_JS_TOOLS: join(root, 'js') },
    encoding: 'utf8', timeout: 2000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  const commands = result.stdout.split('\n');
  const apt = commands.find((line) => line.startsWith('apt-get install -y '));
  assert.ok(commands.includes('apt-get update'));
  for (const pkg of ['binutils', 'build-essential', 'clang-tidy', 'cppcheck',
    'gcc-mingw-w64-x86-64', 'octave-dev', 'libperl-critic-perl', 'libtest2-suite-perl',
    'octave', 'perltidy', 'wine', 'wine64']) assert.ok(apt?.split(' ').includes(pkg), pkg);
  assert.ok(commands.includes(`rustup target add ${targets.join(' ')}`));
  assert.ok(commands.includes('npm install --global typescript@5.9.3'));
  assert.ok(commands.includes('python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.9.6'));
  const js = commands.find((line) => line.startsWith(`npm install --prefix ${join(root, 'js')} `));
  for (const pkg of ['eslint', 'prettier', 'typescript', 'typescript-eslint', '@types/node']) {
    assert.ok(js?.split(' ').some((arg) => arg.startsWith(`${pkg}@`)), pkg);
  }
  for (const pkg of ['mvdan.cc/gofumpt@v0.8.0', 'golang.org/x/tools/cmd/goimports@v0.31.0',
    'honnef.co/go/tools/cmd/staticcheck@v0.8.2', 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0']) {
    assert.ok(commands.includes(`go install ${pkg}`));
  }
  assert.ok(commands.includes('cargo fetch --locked'));
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  for (const [, manifest] of gate.matchAll(/--manifest-path ([\w/.-]+)/g)) {
    assert.ok(commands.includes(`cargo fetch --locked --manifest-path ${manifest}`), manifest);
  }
});

const packageList = (() => {
  const run = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    cwd: new URL('../../', import.meta.url).pathname, encoding: 'utf8', timeout: 30000,
  });
  return run.status === 0 ? run.stdout.trim().split('\n') : null;
})();

function cratePackage(t, { files = packageList, exit = 0 } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'cgt-package-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  // Stub cargo prints a fixed file list, so the step runs without a build.
  writeFileSync(join(root, 'list'), `${files.join('\n')}\n`);
  writeFileSync(join(bin, 'cargo'), `#!/bin/bash\ncat '${join(root, 'list')}'\nexit ${exit}\n`);
  chmodSync(join(bin, 'cargo'), 0o755);
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  const start = gate.indexOf('step "crates.io package: file list and size"');
  assert.ok(start >= 0, 'crates.io package gate step exists');
  const end = gate.indexOf('\nstep ', start + 1);
  assert.ok(end > start, 'crates.io package check is a separate gate step');
  const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail; step() { :; }; ${gate.slice(start, end)}`], {
    cwd: root, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` }, encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(result.error);
  return result;
}

test('crates.io package list of this repository passes', (t) => {
  assert.ok(packageList, 'cargo package --list runs in the repository');
  const result = cratePackage(t);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('crates.io package with an extra path fails and names it', (t) => {
  const result = cratePackage(t, { files: [...packageList, 'tools/gate.sh'] });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /not allowed in the package: tools\/gate\.sh/);
});

test('crates.io package without LICENSE-MIT fails', (t) => {
  const result = cratePackage(t, { files: packageList.filter((name) => name !== 'LICENSE-MIT') });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /missing from the package: LICENSE-MIT/);
});

test('crates.io package fails when cargo fails', (t) => {
  const result = cratePackage(t, { exit: 1 });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  // Trusted publishing: no stored token anywhere in the workflow.
  assert.doesNotMatch(workflow, /secrets\./);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  const publish = workflow.indexOf('\n  publish-crate:\n');
  assert.ok(publish > workflow.indexOf('\n  check:\n'));
  // The check job does not run the full gate; it runs the light check.
  const check = workflow.slice(0, publish);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /run: cargo package --locked/);
  const tail = workflow.slice(publish);
  assert.match(tail, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  const job = tail.split(/\n  [\w-]+:\n/)[1];
  assert.ok(job, 'publish-crate job exists');
  assert.match(job, /needs: check\n/);
  assert.match(job, /environment: crates-io\n/);
  assert.match(job, /    permissions:\n      contents: read\n      id-token: write\n/);
  const uses = [...workflow.matchAll(/uses: (.+)/g)].map((match) => match[1]);
  assert.ok(uses.length >= 4);
  for (const action of uses) assert.match(action, /^[\w-]+\/[\w-]+@[a-f0-9]{40} # (v\d|stable)/);
  assert.match(job, /rust-lang\/crates-io-auth-action@[a-f0-9]{40} # v/);
  assert.match(job, /id: exists/);
  assert.match(job, /index\.crates\.io\//);
  const steps = job.split(/\n      - /).slice(1);
  const publishSteps = steps.filter((step) => step.startsWith('run: cargo publish --locked\n'));
  assert.equal(publishSteps.length, 1);
  assert.match(publishSteps[0], /^run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
}

test('release workflow publishes by tag through trusted publishing with no stored token', () => {
  checkReleaseWorkflow(readFileSync(new URL('./release.yml', import.meta.url), 'utf8'));
});

for (const [name, change] of [
  ['a stored token in the publish step', (w) => w.replace('steps.auth.outputs.token', 'secrets.CARGO_REGISTRY_TOKEN')],
  ['the full gate in the check job', (w) => w.replace('      - run: cargo fetch --locked', '      - run: nice -n 10 tools/gate.sh\n      - run: cargo fetch --locked')],
  ['no id-token permission', (w) => w.replace('      id-token: write\n', '')],
  ['no crates-io environment', (w) => w.replace('    environment: crates-io\n', '')],
]) {
  test(`release workflow rejects ${name}`, () => {
    const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
    checkReleaseWorkflow(workflow);
    const misplaced = change(workflow);
    assert.notEqual(misplaced, workflow, 'mutation must change the workflow');
    assert.throws(() => checkReleaseWorkflow(misplaced), assert.AssertionError);
  });
}

// Each tool of the gate comes from the runner image or from one marker in the setup script.
const runnerImage = ['awk', 'bash', 'c++', 'cargo', 'cc', 'cmp', 'diff', 'find', 'g++', 'gcc', 'git',
  'go', 'node', 'nm', 'nice', 'perl', 'podchecker', 'prove', 'python3', 'rustc', 'rustup', 'sed', 'tar'];
const providers = {
  'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', gofumpt: 'mvdan.cc/gofumpt@',
  goimports: 'cmd/goimports@', 'golangci-lint': 'cmd/golangci-lint@', mh_lint: 'miss_hit==',
  mh_metric: 'miss_hit==', mh_style: 'miss_hit==', maturin: 'maturin==', R: 'r-base', Rscript: 'r-base', mkoctfile: 'octave-dev',
  octave: 'octave', perlcritic: 'libperl-critic-perl', perltidy: 'perltidy', ruff: 'ruff==',
  staticcheck: 'cmd/staticcheck@', tsc: 'typescript@', wine: 'wine', eslint: 'eslint@',
  gprbuild: 'gprbuild', gnat: 'gnat', gnatformat: 'gnatformat', gnatcheck: 'gnatcheck',
  gnatprove: 'gnatprove', prettier: 'prettier@', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
};

function gateTools() {
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  const list = gate.match(/^for tool in ([^;]+); do\n\s+require_tool/m)?.[1] ?? '';
  const names = list.replaceAll('\\\n', ' ').split(/\s+/).filter(Boolean);
  for (const [, name] of gate.matchAll(/command -v ([\w-]+) >\/dev\/null/g)) names.push(name);
  return [...new Set(names)];
}

function toolsWithoutSetup(setup) {
  return gateTools().filter((tool) => !runnerImage.includes(tool) &&
    !setup.includes(providers[tool] ?? `no provider named for ${tool}`));
}

test('every tool of the gate is installed by the setup or is in the runner image', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  assert.deepEqual(toolsWithoutSetup(setup), []);
  assert.ok(gateTools().includes('maturin'));
});

test('a tool removed from the setup makes the check fail and name the tool', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  assert.deepEqual(toolsWithoutSetup(setup.replace(' maturin==1.9.6', '')), ['maturin']);
  assert.deepEqual(toolsWithoutSetup(setup.replaceAll('cppcheck', '')), ['cppcheck']);
});

test('setup fetches every Cargo.lock that the gate uses offline', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  assert.match(gate, /cd python\/pyo3/);
  assert.match(setup, /^cargo fetch --locked --manifest-path python\/pyo3\/Cargo\.toml$/m);
});
