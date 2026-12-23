#!/usr/bin/env bash
# Assemble the dependency-free jar from compiled classes and staged native resources.
set -euo pipefail
cd "$(dirname "$0")/.."
resources=${1:?native resource root required (contains native/)}
output=${2:-target/java/ricemath-cgt.jar}
mkdir -p target/java/main target/java/meta/META-INF
javac --release 22 -Xlint:all -Werror -d target/java/main java/src/main/java/com/ricemath/cgt/*.java
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/meta/META-INF/
jar --create --file "$output" -C target/java/main com -C "$resources" native -C target/java/meta META-INF
