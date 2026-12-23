import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
const cRelease = readFileSync('.github/workflows/c-release.yml', 'utf8');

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
  const pairs = (source) => [...source.matchAll(/- target: ([\w-]+)\n\s+os: ([\w.-]+)/g)]
    .map((match) => `${match[1]}:${match[2]}`);
  assert.deepEqual(pairs(workflow), pairs(cRelease));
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
