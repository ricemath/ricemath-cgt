#!/usr/bin/env bash
# Offline Java compilation, replay, loader and documented example checks.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in javac java javadoc jar; do
    command -v "$tool" >/dev/null 2>&1 || { echo "required tool $tool is not installed" >&2; exit 1; }
done
mkdir -p target/java/main target/java/test target/java/example target/java/packed/com/ricemath/cgt/native
javac --release 22 -Xlint:all -Werror -d target/java/main java/src/main/java/com/ricemath/cgt/*.java
javac --release 22 -Xlint:all -Werror -cp target/java/main -d target/java/test java/src/test/java/com/ricemath/cgt/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/doc java/src/main/java/com/ricemath/cgt/*.java
jar --create --file target/java/ricemath-cgt.jar -C target/java/main .
lib="$PWD/target/release/libricemath_cgt_capi.so"
cp_path="target/java/ricemath-cgt.jar:target/java/test"
java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib="$lib" -cp "$cp_path" com.ricemath.cgt.BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib="$lib" -cp "$cp_path" com.ricemath.cgt.ReplayTest "$1"
# Fresh JVMs prevent a previously loaded library from masking selection errors.
RICEMATH_CGT_LIB=/nonexistent java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib="$lib" -cp "$cp_path" com.ricemath.cgt.LoaderTest success
RICEMATH_CGT_LIB="$lib" java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib=/nonexistent -cp "$cp_path" com.ricemath.cgt.LoaderTest success
RICEMATH_CGT_LIB= java --enable-native-access=ALL-UNNAMED -Djava.library.path="$PWD/target/release" -cp "$cp_path" com.ricemath.cgt.LoaderTest success
RICEMATH_CGT_LIB= java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp "$cp_path" com.ricemath.cgt.LoaderTest failure
cp "$lib" target/java/packed/com/ricemath/cgt/native/
jar --create --file target/java/packed.jar -C target/java/main . -C target/java/packed .
RICEMATH_CGT_LIB= java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp target/java/packed.jar:target/java/test com.ricemath.cgt.LoaderTest success
# Compile the exact complete example in the user page and compare its output.
awk '/^```java$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md > target/java/example/Example.java
awk '/^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md > target/java/example/expected.txt
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-cgt.jar -d target/java/example target/java/example/Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib="$lib" -cp target/java/ricemath-cgt.jar:target/java/example Example > target/java/example/actual.txt
diff -u target/java/example/expected.txt target/java/example/actual.txt
echo 'Java README example: PASS'
