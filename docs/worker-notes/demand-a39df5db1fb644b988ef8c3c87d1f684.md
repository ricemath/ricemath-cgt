# CGT-LINT-CLEAR-ALL

Clear the five Go lint findings (gocritic in go/thermograph.go, errcheck in go/pages_test.go) without changing behaviour or the public API. Shrink tools/lint/baseline.txt only when an exception is removed by a real fix; keep a site only with a specific written reason.

The baseline currently lists one NOLINT in excel-xll/tests/harness.c. Next: run golangci-lint on the Go package, read the two files, and fix the findings in place.

Project golangci-lint is clean because hugeParam is off by default. A run with hugeParam on reports thermograph.go:14,18,22,26 (2096-byte value receiver). Strict errcheck reports pages_test.go fmt.Fprintf. The harness NOLINT already names its reason (one translation unit includes docs.c), so the baseline line stays.

Moved the 32-point walls behind pointers and checked fmt.Fprintf. Next: gofmt, thermograph tests, and the hugeParam lint again.

hugeParam is gone (0 gocritic on the strict run). errcheck on fmt.Fprintf is gone. go test ./... passed 137 tests. check_lints.py: ok, 1 baseline exception left (harness.c, reason already written). Next: tools/gate.sh.

About 5 minutes left. tools/gate.sh reached cargo doc with every earlier step passing, then the 15-minute run was stopped before the Go section. Separate Go checks passed: vet, race tests for Thermograph and Page, arm64 and s390x builds, staticcheck, golangci-lint, gofumpt.

Fixed 5 (gocritic hugeParam 4 on Thermograph value methods, errcheck 1 on fmt.Fprintf). Left 1 with a reason: excel-xll/tests/harness.c includes docs.c so the document checks share one translation unit. Value receivers and returned wall points are unchanged.
- 2026-12-17T15:24:47Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md.
- 2026-12-17T15:25:51Z launcher: no commit for 61 s; 186 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md.
- 2026-12-17T15:26:55Z launcher: no commit for 61 s; 250 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md.
- 2026-12-17T15:27:58Z launcher: no commit for 60 s; 313 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md.
- 2026-12-17T15:29:06Z launcher: no commit for 62 s; 380 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md.
- 2026-12-17T15:30:10Z launcher: no commit for 61 s; 444 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md.
- 2026-12-17T15:32:20Z launcher: no commit for 61 s; 575 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md, go/pages_test.go, go/thermograph.go, go/thermograph_test.go.
- 2026-12-17T15:33:23Z launcher: no commit for 60 s; 638 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md, go/pages_test.go, go/thermograph.go, go/thermograph_test.go.
- 2026-12-17T15:35:02Z launcher: no commit for 62 s; 737 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md, go/pages_test.go, go/thermograph.go, go/thermograph_test.go.
- 2026-12-17T15:36:09Z launcher: no commit for 62 s; 804 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md, go/pages_test.go, go/thermograph.go, go/thermograph_test.go.
- 2026-12-17T15:37:14Z launcher: no commit for 61 s; 868 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md, go/pages_test.go, go/thermograph.go, go/thermograph_test.go.
- 2026-12-17T15:38:19Z launcher: no commit for 63 s; 934 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md, go/pages_test.go, go/thermograph.go, go/thermograph_test.go.
- 2026-12-17T15:39:25Z launcher: no commit for 60 s; 1000 s elapsed. Files changed so far: docs/worker-notes/demand-a39df5db1fb644b988ef8c3c87d1f684.md, go/pages_test.go, go/thermograph.go, go/thermograph_test.go.
