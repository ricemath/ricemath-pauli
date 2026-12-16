package pauli

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenseFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenseFilesPresent checks that each license file is in the module folder and not empty.
func TestLicenseFilesPresent(t *testing.T) {
	for _, name := range licenseFiles {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: empty", name)
		}
	}
}

// TestLicenseFilesEqualRoot checks that each copy equals the root file. It skips outside a clone.
func TestLicenseFilesEqualRoot(t *testing.T) {
	for _, name := range licenseFiles {
		root := repoFile(t, name)
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, data) {
			t.Errorf("%s: differs from the repository root file", name)
		}
	}
}
