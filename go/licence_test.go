package cgt

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceFiles {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
		} else if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy is equal to the file in the repository root.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceFiles {
		t.Run(name, func(t *testing.T) {
			root := repoFile(t, name)
			local, err := fs.ReadFile(os.DirFS("."), name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if !bytes.Equal(root, local) {
				t.Errorf("%s: go/%s differs from the root file", name, name)
			}
		})
	}
}
