#!/usr/bin/env bash
# Offline Java compilation, replay, loader and documented example checks.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in javac java javadoc jar; do
    command -v "$tool" >/dev/null 2>&1 || { echo "required tool $tool is not installed" >&2; exit 1; }
done
mkdir -p target/java/main target/java/test target/java/example
javac --release 22 -Xlint:all -Werror -d target/java/main java/src/main/java/com/ricemath/cgt/*.java
javac --release 22 -Xlint:all -Werror -cp target/java/main -d target/java/test java/src/test/java/com/ricemath/cgt/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/doc java/src/main/java/com/ricemath/cgt/*.java
java -cp target/java/main:target/java/test com.ricemath.cgt.PackagingTest
node --test java/tests/workflow.mjs
jar --create --file target/java/plain.jar -C target/java/main .
lib="$PWD/target/release/libricemath_cgt_capi.so"
cp_path="target/java/plain.jar:target/java/test"
java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib="$lib" -cp "$cp_path" com.ricemath.cgt.BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib="$lib" -cp "$cp_path" com.ricemath.cgt.ReplayTest "$1"
# Fresh JVMs prevent a previously loaded library from masking selection errors.
RICEMATH_CGT_LIB=/nonexistent java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib="$lib" -cp "$cp_path" com.ricemath.cgt.LoaderTest success
RICEMATH_CGT_LIB="$lib" java --enable-native-access=ALL-UNNAMED -Dricemath.cgt.lib=/nonexistent -cp "$cp_path" com.ricemath.cgt.LoaderTest success
RICEMATH_CGT_LIB= java --enable-native-access=ALL-UNNAMED -Djava.library.path="$PWD/target/release" -cp "$cp_path" com.ricemath.cgt.LoaderTest success
RICEMATH_CGT_LIB= java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp "$cp_path" com.ricemath.cgt.LoaderTest failure
resources=$(mktemp -d target/java/natives.XXXXXX)
case "$(uname -s)" in
    Linux) os=linux; filename=libricemath_cgt_capi.so ;;
    Darwin) os=macos; filename=libricemath_cgt_capi.dylib ;;
    *) echo 'Unsupported gate host' >&2; exit 1 ;;
esac
case "$(uname -m)" in
    x86_64|amd64) arch=x86_64 ;;
    aarch64|arm64) arch=aarch64 ;;
    *) echo 'Unsupported gate architecture' >&2; exit 1 ;;
esac
mkdir -p "$resources/native/$os-$arch"
cp "$PWD/target/release/$filename" "$resources/native/$os-$arch/"
bash java/pack.sh "$resources"
cp_path="target/java/ricemath-cgt.jar:target/java/test"
# Clear all JVM injection and native search environment settings for jar-only replay.
clean_java() {
    env -u RICEMATH_CGT_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
        -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED "$@"
}
clean_java -cp "$cp_path" com.ricemath.cgt.ReplayTest "$1"
clean_java -cp "$cp_path" com.ricemath.cgt.BindingTest
clean_java -cp "$cp_path" com.ricemath.cgt.ExtractionTest
clean_java -Dos.arch=not-packaged -Djava.library.path=/nonexistent -cp "$cp_path" com.ricemath.cgt.LoaderTest failure
# Compile the exact complete example in the user page and compare its output.
awk '/^```java$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md > target/java/example/Example.java
awk '/^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md > target/java/example/expected.txt
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-cgt.jar -d target/java/example target/java/example/Example.java
clean_java -cp target/java/ricemath-cgt.jar:target/java/example Example > target/java/example/actual.txt
diff -u target/java/example/expected.txt target/java/example/actual.txt
echo 'Java README example: PASS'
