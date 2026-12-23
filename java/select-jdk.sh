#!/usr/bin/env bash
# Select a runner's preinstalled JDK; do not download tools.
set -euo pipefail
for variable in JAVA_HOME_25_X64 JAVA_HOME_25_ARM64 JAVA_HOME; do
    candidate=${!variable:-}
    [ -n "$candidate" ] || continue
    if [[ "${RUNNER_OS:-}" == Windows ]]; then candidate=$(cygpath -u "$candidate"); fi
    [ -x "$candidate/bin/javac" ] || continue
    version=$("$candidate/bin/javac" -version 2>&1)
    major=${version#javac }
    major=${major%%.*}
    if [[ "$major" =~ ^[0-9]+$ ]] && (( major >= 22 )); then
        if [[ "${RUNNER_OS:-}" == Windows ]]; then candidate=$(cygpath -m "$candidate"); fi
        echo "JAVA_HOME=$candidate" >> "$GITHUB_ENV"
        echo "$candidate/bin" >> "$GITHUB_PATH"
        exit 0
    fi
done
echo 'A preinstalled JDK 22 or later is required on this runner' >&2
exit 1
