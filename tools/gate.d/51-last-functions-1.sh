step "COBOL: version text matches the package version"
mkdir -p target/cobol
cobc -x -free -Wall -I cobol/copy -o target/cobol/version cobol/test/version.cob target/release/libricemath_cgt_capi.a -ldl -lpthread -lm
RICEMATH_CGT_EXPECTED_VERSION=$(python3 -I -c 'import pathlib, tomllib; print(tomllib.loads(pathlib.Path("Cargo.toml").read_text())["package"]["version"])') target/cobol/version
