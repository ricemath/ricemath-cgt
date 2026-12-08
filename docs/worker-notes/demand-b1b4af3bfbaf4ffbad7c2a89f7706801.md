# Worker notes: CGT-PYPI-PUBLISH-JOB

- Plan: read AGENTS.md and wheels.yml, add a publish job on py-v* tags with trusted publishing, pin all uses: lines, add a gate check in tools/gate.sh, write docs/python-release.md.
- Why: owner wants pyrmathcgt publishable from main; nothing is uploaded by this change.
- Done: wheels.yml (py-v trigger, publish job, artifact renamed to wheels-*), gate check, docs. Check verified on good and 3 broken copies. Next: full gate run if tools exist, then commit.
