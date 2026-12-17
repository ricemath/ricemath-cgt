# CGT-LINT-CLEAR-ALL

Clear the five Go lint findings (gocritic in go/thermograph.go, errcheck in go/pages_test.go) without changing behaviour or the public API. Shrink tools/lint/baseline.txt only when an exception is removed by a real fix; keep a site only with a specific written reason.

The baseline currently lists one NOLINT in excel-xll/tests/harness.c. Next: run golangci-lint on the Go package, read the two files, and fix the findings in place.
