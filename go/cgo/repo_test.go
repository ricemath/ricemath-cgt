//go:build cgo && ricemath_capi

package cgtcgo

import (
	"fmt"
	"os"
	"path/filepath"
	"testing"
)

// repoPath returns the path of rel in the repository. A missing path is a fault when
// RICEMATH_REPO_TESTS is 1 and a skip otherwise.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	root, err := repoRoot()
	if err == nil {
		path := filepath.Join(root, filepath.FromSlash(rel))
		if _, err = os.Stat(path); err == nil {
			return path
		}
	}
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not in a clone of the repository", rel)
	} else {
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return ""
}

// repoRoot returns the parent folder of the folder that holds go.mod.
func repoRoot() (string, error) {
	dir, err := os.Getwd()
	if err != nil {
		return "", fmt.Errorf("working folder: %w", err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir), nil
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return "", fmt.Errorf("go.mod not found")
		}
		dir = parent
	}
}
