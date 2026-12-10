set -e
cd go
sed -i 's#github.com/ricemath/ricemath-cgt-rust/go#ricemath.com/cgt#' go.mod cgo/*.go *_test.go ../docs/go.md ../README.md
sed -i 's#^//go:build cgo$#//go:build cgo \&\& ricemath_capi#' cgo/cgtcgo.go cgo/cgtcgo_test.go
sed -i 's#"\.\./tests/fixtures/exact.tsv"#"testdata/fixtures/exact.tsv"#' cgt_test.go dyadic_test.go replay_test.go
sed -i 's#"\.\./\.\./tests/fixtures/exact.tsv"#"../testdata/fixtures/exact.tsv"#' cgo/cgtcgo_test.go
sed -i 's#nimDataReplay(t, "\.\./\(tests/data/[a-z_0-9]*\.tsv\)"#nimDataReplay(t, repoPath(t, "\1")#; s#os.ReadFile("\.\./\(tests/data/nim_log.tsv\)")#os.ReadFile(repoPath(t, "\1"))#' nimfield_test.go
sed -i 's#fixture.Read("\.\./\(tests/data/[a-z_]*.tsv\)")#fixture.Read(repoPath(t, "\1"))#' nimpos_test.go
sed -i 's#replayFile(t, "\.\./\(tests/data/[a-z_]*.tsv\)"#replayFile(t, repoPath(t, "\1")#' hackenbush_test.go octal_test.go
sed -i 's#os.ReadFile("\.\./Cargo.toml")#repoFile(t, "Cargo.toml")#' cgt_test.go
sed -i 's#fs.ReadFile(os.DirFS("\.\./src"), module+".rs")#fs.ReadFile(repoDir(t, "src"), module+".rs")#' wythoff_test.go
sed -i 's#const freshPath = "\.\./\.\./tests/sverif/generated/fresh_points.tsv"#const freshRel = "tests/sverif/generated/fresh_points.tsv"#' cgo/cgtcgo_test.go
sed -i 's#os.ReadFile(freshPath)#os.ReadFile(repoPath(t, freshRel))#' cgo/cgtcgo_test.go
git diff --stat | tail -3
grep -rn '\.\./' --include=*.go . | grep -v '#cgo' || true
