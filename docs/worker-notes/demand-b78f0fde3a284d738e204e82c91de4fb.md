Plan: edit .github/workflows/ci.yml to run gate in the shared image (digest as given), add gate-setup.sh with only cargo fetch, update gate-prerequisites.mjs cases.
Why: the task text asks for the image-based gate job; tools/gate.sh stays untouched.
