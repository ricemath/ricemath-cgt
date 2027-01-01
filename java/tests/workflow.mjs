import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';

const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
const cRelease = readFileSync('.github/workflows/c-release.yml', 'utf8');

function assertNativeResourceSet(source, expected) {
  const matrix = source.match(/matrix: &platforms\n([\s\S]*?)\n    runs-on:/);
  assert.ok(matrix, 'Missing native platforms matrix');
  const entries = matrix[1].split(/^\s+- target:/m).slice(1);
  assert.ok(entries.length > 0, 'Empty native platforms matrix');
  const resources = entries.map((entry) => {
    const platform = entry.match(/^\s+platform: ([\w-]+)\s*$/m);
    const library = entry.match(/^\s+library: ([\w.-]+)\s*$/m);
    assert.ok(platform && library, 'Matrix entry needs platform and library');
    return `${platform[1]}/${library[1]}`;
  });
  assert.deepEqual([...new Set(resources)].sort(), [...new Set(expected)].sort());
}

test('Maven native resource set matches the platforms matrix', () => {
  const program = `
import ast
import json
from pathlib import Path
tree = ast.parse(Path("java/check-native-set.py").read_text())
assignments = [node for node in tree.body if isinstance(node, ast.Assign)
               and any(isinstance(target, ast.Name) and target.id == "EXPECTED"
                       for target in node.targets)]
assert len(assignments) == 1
print(json.dumps(sorted(ast.literal_eval(assignments[0].value))))
`;
  const result = spawnSync('python3', ['-c', program], { encoding: 'utf8', timeout: 2000 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  const expected = JSON.parse(result.stdout);
  assertNativeResourceSet(workflow, expected);
  const entry = workflow.match(/^          - target: aarch64-pc-windows-msvc\n(?:            [^\n]+\n)+/m);
  assert.ok(entry, 'Missing Windows ARM64 matrix entry');
  assert.throws(() => assertNativeResourceSet(workflow.replace(entry[0], ''), expected),
    { code: 'ERR_ASSERTION' }, 'Removing a matrix entry must fail');
  const added = entry[0].replaceAll('windows-aarch64', 'windows-test');
  assert.throws(() => assertNativeResourceSet(workflow.replace(entry[0], entry[0] + added), expected),
    { code: 'ERR_ASSERTION' }, 'Adding a matrix entry must fail');
});

test('Maven publication requires a v tag and the protected environment', () => {
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /workflow_dispatch:/);
  const publish = workflow.slice(workflow.indexOf('\n  publish:'));
  assert.match(publish, /needs: \[assemble, replay\]/);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /run: python3 java\/central-status\.py/);
  const status = readFileSync("java/central-status.py", "utf8");
  assert.match(status, /GITHUB_REF_NAME.*version/);
  assert.match(publish, /MAVEN_CENTRAL_USERNAME/);
  assert.match(publish, /MAVEN_CENTRAL_PASSWORD/);
  assert.match(publish, /MAVEN_GPG_KEY/);
  assert.match(publish, /Missing Maven Central secret:/);
  assert.match(status, /already exists on Maven Central/);
  assert.match(publish, /if: steps.central.outputs.exists != 'true'/);
  assert.doesNotMatch(workflow.slice(0, workflow.indexOf('\n  publish:')), /mvn.*deploy/);
});

test('Maven matrix matches real C runners and all actions have full pins', () => {
  const pairs = (source) => [...source.matchAll(/- target: ([\w-]+)\n\s+os: ([\w.-]+)(?:\n\s+(?:shared|static|platform|library): [^\n]+)*(?:\n\s+level: ([\w-]+))?/g)]
    .filter((match) => !match[3] || match[3] === 'baseline')
    .map((match) => `${match[1]}:${match[2]}`);
  assert.deepEqual([...new Set(pairs(workflow))].sort(), [...new Set(pairs(cRelease))].sort());
  const actions = [...workflow.matchAll(/uses:\s*(\S+)/g)];
  assert.ok(actions.length > 0);
  for (const [, action] of actions) {
    assert.match(action, /^[\w-]+\/[\w-]+@[a-f0-9]{40}$/);
    assert.ok(!action.startsWith('ricemath/'));
  }
  assert.doesNotMatch(workflow, /uses:.*\/\.github\/workflows\//);
  assert.match(workflow, /needs: assemble/);
  assert.match(workflow, /com\.ricemath\.cgt\.ReplayTest/);
  assert.doesNotMatch(workflow, /-Dricemath\.cgt\.lib|LD_LIBRARY_PATH=/);
});

for (const [response, expectedStatus, expectedText] of [
  [200, 0, 'exists=true'],
  [404, 0, 'exists=false'],
  [503, 1, 'HTTP 503'],
  ['timeout', 1, 'unavailable'],
  ['wrong-tag', 1, 'Tag must be'],
]) {
  test(`Central preflight handles ${response} without publishing or network access`, () => {
    const program = `
import contextlib
import io
import os
import runpy
import tomllib
import tempfile
import urllib.error
from pathlib import Path
from unittest.mock import patch
version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
response = ${JSON.stringify(String(response))}
os.environ["GITHUB_REF_NAME"] = "wrong" if response == "wrong-tag" else f"v{version}"
if response == "timeout":
    result = patch("urllib.request.urlopen", side_effect=urllib.error.URLError("unavailable"))
elif response in ("404", "503"):
    result = patch("urllib.request.urlopen", side_effect=urllib.error.HTTPError("test", int(response), "test", {}, None))
else:
    result = patch("urllib.request.urlopen", return_value=contextlib.nullcontext(io.BytesIO()))
with tempfile.TemporaryDirectory() as temporary:
    output = Path(temporary) / "output"
    os.environ["GITHUB_OUTPUT"] = str(output)
    with result as request:
        runpy.run_path("java/central-status.py", run_name="__main__")
        request.assert_called_once()
    print(output.read_text())
`;
    const result = spawnSync('python3', ['-c', program], { encoding: 'utf8', timeout: 2000 });
    assert.ifError(result.error);
    assert.equal(result.status, expectedStatus, result.stdout + result.stderr);
    assert.ok((result.stdout + result.stderr).includes(expectedText), result.stdout + result.stderr);
  });
}

for (const mode of ['complete', 'missing', 'empty', 'extra']) {
  test(`Native resource set rejects incomplete artifacts: ${mode}`, () => {
    const program = `
import os
import runpy
import tempfile
from pathlib import Path
script = Path("java/check-native-set.py").resolve()
mode = ${JSON.stringify(mode)}
with tempfile.TemporaryDirectory() as temporary:
    os.chdir(temporary)
    root = Path("java/src/main/resources/native")
    names = [
        "linux-x86_64/libricemath_cgt_capi.so",
        "linux-aarch64/libricemath_cgt_capi.so",
        "macos-x86_64/libricemath_cgt_capi.dylib",
        "macos-aarch64/libricemath_cgt_capi.dylib",
        "windows-x86_64/ricemath_cgt_capi.dll",
        "windows-aarch64/ricemath_cgt_capi.dll",
    ]
    if mode == "missing":
        names.pop()
    if mode == "extra":
        names.append("other/library")
    for name in names:
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        empty = mode == "empty" and name == "windows-aarch64/ricemath_cgt_capi.dll"
        path.write_bytes(b"" if empty else b"test-library")
    runpy.run_path(str(script), run_name="__main__")
`;
    const result = spawnSync('python3', ['-c', program], { encoding: 'utf8', timeout: 2000 });
    assert.ifError(result.error);
    assert.equal(result.status, mode === 'complete' ? 0 : 1, result.stdout + result.stderr);
    assert.match(result.stdout + result.stderr, mode === 'complete' ? /all six platforms/ : /mismatch|Empty/);
  });
}
