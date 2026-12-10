package cgt

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoTB is the part of testing.TB that the repository helpers use.
type repoTB interface {
	Helper()
	Fatalf(string, ...any)
	Skipf(string, ...any)
}

// repoRoot returns the parent folder of the folder that holds go.mod: the root of a clone.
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

// repoPath returns the path of rel in the repository. A missing path is a fault when
// RICEMATH_REPO_TESTS is 1 and a skip otherwise.
func repoPath(t repoTB, rel string) string {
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

// repoFile reads the file rel of the repository.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir returns the folder rel of the repository.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
