"""Check .github/workflows/npm.yml with plain text rules (standard library only).

The publish must run only on a tag npm-v<version>, and only in the environment npm.
A manual run (workflow_dispatch) must not publish. Every action must be pinned by a
40-character commit sha. Run with --self-test to check that each rule rejects a bad file.
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/npm.yml")
TAG_GATE = "github.ref_type == 'tag'"
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?@[0-9a-f]{40}\b"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")


def find_jobs(lines: list[str]) -> list[list[object]]:
    """Return [name, first line index, end index] for each job under jobs:."""
    found = []
    in_jobs = False
    for index, line in enumerate(lines):
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            found.append([match.group(1), index, len(lines)])
    for pos in range(len(found) - 1):
        found[pos][2] = found[pos + 1][1]
    return found


def check_trigger(lines: list[str], errors: list[tuple[int, str]]) -> None:
    """Check the tag pattern of on.push and the manual trigger."""
    tag_lines = [
        (index, line) for index, line in enumerate(lines) if re.match(r"^    tags:", line)
    ]
    if not tag_lines:
        errors.append((0, "on.push has no tags line"))
    for index, line in tag_lines:
        match = re.match(r"^    tags:\s*\[(.*)\]\s*$", line)
        values = []
        if match:
            values = [v.strip().strip("\"'") for v in match.group(1).split(",") if v.strip()]
        if values != ["npm-v*"]:
            errors.append((index + 1, f"tag pattern must be npm-v*, found {values}"))
    if not any(re.match(r"^  workflow_dispatch:\s*$", line) for line in lines):
        errors.append((0, "workflow_dispatch trigger missing"))


def check_version_step(start: int, job: list[str], errors: list[tuple[int, str]]) -> None:
    """Require the tag/version check in a job that publishes."""
    text = "\n".join(job)
    if any(needle not in text for needle in ("npm-v", "package.json", "exit 1")):
        errors.append((start + 1, "tag/version check is missing"))


def check_job(name: str, start: int, job: list[str], errors: list[tuple[int, str]]) -> None:
    """Check every npm publish line and the tag/version check of one job."""
    if_lines = [line for line in job if re.match(r"^    if:", line)]
    if_value = if_lines[0] if if_lines else ""
    has_environment = any(line.strip() == "environment: npm" for line in job)
    publishes = []
    for offset, line in enumerate(job):
        if not PUBLISH.search(line):
            continue
        number = start + offset + 1
        if "--dry-run" in line:
            continue
        publishes.append(number)
        if TAG_GATE not in if_value:
            errors.append(
                (number, f"npm publish without --dry-run can run on workflow_dispatch (job {name})")
            )
        if "--provenance" not in line:
            errors.append((number, "the publish must use --provenance"))
        if not has_environment:
            errors.append((number, "publish has no environment: npm"))
        if "'npm-v'" not in if_value:
            errors.append((number, "publish must run only for a tag that starts with npm-v"))
    if publishes:
        check_version_step(start, job, errors)


def check_pins(lines: list[str], errors: list[tuple[int, str]]) -> None:
    """Check that every uses: line is pinned by a 40-character sha."""
    for index, line in enumerate(lines):
        if USES.match(line) and not PIN.match(line):
            errors.append((index + 1, "action is not pinned by a 40-character sha"))


def check(text: str) -> list[tuple[int, str]]:
    """Return a list of (line number, message). Line 0 means the whole file."""
    lines = text.split("\n")
    errors = []
    check_trigger(lines, errors)
    jobs = find_jobs(lines)
    publish_count = 0
    for name, start, end in jobs:
        job = lines[start:end]
        publish_count += sum(1 for line in job if PUBLISH.search(line) and "--dry-run" not in line)
        check_job(name, start, job, errors)
    if publish_count == 0:
        errors.append((0, "no npm publish step without --dry-run"))
    check_pins(lines, errors)
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  test:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm publish --dry-run --access public
        working-directory: wasm/js
        if: github.event_name == 'workflow_dispatch'
  publish:
    needs: test
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag
        run: |
          version=$(node -p "require('./package.json').version")
          if [ "$GITHUB_REF_NAME" != "npm-v$version" ]; then echo "bad tag" >&2; exit 1; fi
        working-directory: wasm/js
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""

CASES = (
    (
        "manual run can publish",
        GOOD.replace(
            "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
            "    if: always()",
        ),
        "without --dry-run can run on workflow_dispatch",
    ),
    (
        "publish without environment",
        GOOD.replace("    environment: npm\n", ""),
        "publish has no environment: npm",
    ),
    (
        "wrong tag pattern",
        GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "tag pattern must be npm-v*",
    ),
    (
        "missing tag/version check",
        GOOD.replace("exit 1; fi", "true; fi"),
        "tag/version check is missing",
    ),
    (
        "action not pinned by sha",
        GOOD.replace(
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
            "actions/checkout@v4",
        ),
        "not pinned by a 40-character sha",
    ),
)


def self_test() -> int:
    """Check the good file and each bad file. Return the exit status."""
    failed = []
    if check(GOOD):
        failed.append(f"good file rejected: {check(GOOD)}")
    for name, bad, expected in CASES:
        messages = [message for _, message in check(bad)]
        if not any(expected in message for message in messages):
            failed.append(f"{name}: expected '{expected}', got {messages}")
    if failed:
        for message in failed:
            print(f"check_npm_workflow self-test: {message}", file=sys.stderr)
        return 1
    print(f"check_npm_workflow self-test: good file and {len(CASES)} bad files behave as expected")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow file named in argv."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    path = pathlib.Path(argv[1]) if len(argv) > 1 else WORKFLOW
    errors = check(path.read_text(encoding="utf-8"))
    for number, message in errors:
        where = f"{path}:{number}" if number else f"{path}"
        print(f"{where}: {message}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_npm_workflow: {path} passes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
