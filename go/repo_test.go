package pauli

import (
	"errors"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// repoPath finds the repository relative to the module, including from subpackages.
func repoPath(t *testing.T, rel string) string {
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

func repoError(t *testing.T, rel string, err error) {
	t.Helper()
	if errors.Is(err, os.ErrNotExist) && os.Getenv("RICEMATH_REPO_TESTS") != "1" {
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	t.Fatalf("%s: %v", rel, err)
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		repoError(t, rel, err)
	}
	return data
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := repoPath(t, rel)
	info, err := os.Stat(path)
	if err != nil {
		repoError(t, rel, err)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	return os.DirFS(path)
}

// Given a missing repository input, when strict mode changes, then it skips or fails with its path.
func TestRepoInputsMissing(t *testing.T) {
	const rel = "tests/missing-go-repo-input"
	if mode := os.Getenv("RICEMATH_TEST_REPO_INPUT"); mode != "" {
		if mode == "file" {
			repoFile(t, rel)
		} else {
			repoDir(t, rel)
		}
		t.Fatal("missing input returned")
	}
	executable, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	for _, mode := range []string{"file", "dir"} {
		for _, strict := range []string{"0", "1"} {
			t.Run(mode+strict, func(t *testing.T) {
				cmd := exec.Command(executable, "-test.run=^TestRepoInputsMissing$", "-test.v")
				cmd.Env = append(os.Environ(), "RICEMATH_TEST_REPO_INPUT="+mode, "RICEMATH_REPO_TESTS="+strict)
				out, err := cmd.CombinedOutput()
				if (err != nil) != (strict == "1") {
					t.Fatalf("strict=%s: %v\n%s", strict, err, out)
				}
				if !strings.Contains(string(out), rel) {
					t.Fatalf("missing path: %s", out)
				}
				if strict == "0" && !strings.Contains(string(out), rel+": not in a clone of the repository") {
					t.Fatalf("missing skip reason: %s", out)
				}
			})
		}
	}
}

// Given copied fixtures, when one differs, then the gate check fails and names both files.
func TestGateRejectsFixtureDrift(t *testing.T) {
	source := string(repoFile(t, "tools/gate.sh"))
	_, block, ok := strings.Cut(source, "for copy in go/testdata/fixtures/*; do\n")
	if !ok {
		t.Fatal("fixture check missing")
	}
	block, _, ok = strings.Cut(block, "\ndone")
	if !ok {
		t.Fatal("fixture check terminator missing")
	}
	script := "fail() { printf '%s\\n' \"$*\" >&2; exit 1; }\nfor copy in go/testdata/fixtures/*; do\n" + block + "\ndone\n"
	dir := t.TempDir()
	copyPath, original := "go/testdata/fixtures/paulis.tsv", "tests/fixtures/paulis.tsv"
	data := must(os.ReadFile("testdata/fixtures/paulis.tsv"))
	for _, name := range []string{copyPath, original} {
		path := filepath.Join(dir, name)
		if err := os.MkdirAll(filepath.Dir(path), 0o700); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, data, 0o600); err != nil { //nolint:gosec // Both paths are fixed fixture names under the test temporary directory.
			t.Fatal(err)
		}
	}
	run := func() ([]byte, error) {
		cmd := exec.Command("bash", "-c", script) //nolint:gosec // Run only the fixture comparison block from the repository gate.
		cmd.Dir = dir
		return cmd.CombinedOutput()
	}
	if out, err := run(); err != nil {
		t.Fatalf("equal copies rejected: %v\n%s", err, out)
	}
	if err := os.WriteFile(filepath.Join(dir, copyPath), append(data, '\n'), 0o600); err != nil { //nolint:gosec // The fixture copy path is fixed under the test temporary directory.
		t.Fatal(err)
	}
	out, err := run()
	if err == nil || !strings.Contains(string(out), copyPath) || !strings.Contains(string(out), original) {
		t.Fatalf("drift diagnostic: %v\n%s", err, out)
	}
}
