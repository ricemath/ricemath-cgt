Plan: edit .github/workflows/ci.yml to run gate in the shared image (digest as given), add gate-setup.sh with only cargo fetch, update gate-prerequisites.mjs cases.
Why: the task text asks for the image-based gate job; tools/gate.sh stays untouched.
- 13:12 replacing CI tests block (lines 242-305) and tool-install tests (411-454) in gate-prerequisites.mjs; rewriting ci.yml and gate-setup.sh per task text.
- 13:2x prerequisite tests pass (84/84); ci.yml, gate-setup.sh written; only ci.yml runs gate.sh. Next: run workflow pin check, commit.
