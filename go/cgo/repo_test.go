//go:build cgo && ricemath_capi

package paulicgo

import (
	"errors"
	"os"
	"path/filepath"
	"testing"
)

// repoPath finds the repository relative to the module, including from subpackages.
func repoPath(t testing.TB, rel string) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Join(filepath.Dir(dir), filepath.FromSlash(rel))
		} else if !errors.Is(err, os.ErrNotExist) {
			t.Fatal(err)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatalf("%s: cannot find go.mod", rel)
		}
		dir = parent
	}
}

func repoError(t testing.TB, rel string, err error) {
	t.Helper()
	if errors.Is(err, os.ErrNotExist) && os.Getenv("RICEMATH_REPO_TESTS") != "1" {
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	t.Fatalf("%s: %v", rel, err)
}

func repoFile(t testing.TB, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		repoError(t, rel, err)
	}
	return data
}
