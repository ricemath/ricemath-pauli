package pauli

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// readmePair is a go block of go/README.md and the text block after it.
type readmePair struct{ code, want string }

func readmePairs(t *testing.T) []readmePair {
	t.Helper()
	page := string(must(os.ReadFile("README.md")))
	main, _, _ := strings.Cut(page, "\n## Technical notes")
	re := regexp.MustCompile("```go\n([^`]*)```\n\n```text\n([^`]*)```")
	found := re.FindAllStringSubmatch(main, -1)
	pairs := make([]readmePair, 0, len(found))
	for _, m := range found {
		pairs = append(pairs, readmePair{m[1], m[2]})
	}
	return pairs
}

// runReadmeProgram runs source as a program of a temporary module that uses this module.
func runReadmeProgram(t *testing.T, source string) string {
	t.Helper()
	dir := t.TempDir()
	here := must(filepath.Abs("."))
	mod := "module example.com/readme\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-pauli-rust/go v0.0.0\n\n" +
		"replace github.com/ricemath/ricemath-pauli-rust/go => " + here + "\n"
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOPROXY=off", "GOWORK=off", "GOTOOLCHAIN=local", "GOFLAGS=-mod=mod", "CGO_ENABLED=0")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("example failed: %v\n%s", err, out)
	}
	return string(out)
}

// Given the examples of go/README.md, when each runs, then its output equals the text block after it.
func TestReadmeExamplesPrintTheShownOutput(t *testing.T) {
	var snippets []readmePair
	for _, pair := range readmePairs(t) {
		if strings.HasPrefix(pair.code, "package main\n") {
			if got := runReadmeProgram(t, pair.code); got != pair.want {
				t.Errorf("program output differs\ngot:\n%s\nwant:\n%s", got, pair.want)
			}
		} else if strings.Contains(pair.code, "pauli.") {
			snippets = append(snippets, pair)
		}
	}
	if len(snippets) < 30 {
		t.Fatalf("want an example for each function, found %d", len(snippets))
	}
	program := "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"io\"\n\t\"math/rand/v2\"\n\t\"os\"\n\t\"strings\"\n\n" +
		"\tpauli \"github.com/ricemath/ricemath-pauli-rust/go\"\n)\n\n" +
		"var (\n\t_ = errors.New\n\t_ = io.EOF\n\t_ = rand.NewPCG\n\t_ = os.Stdout\n\t_ = strings.NewReader\n)\n\n"
	for i, pair := range snippets {
		body := strings.ReplaceAll(strings.TrimRight(pair.code, "\n"), "\n", "\n\t")
		program += "func example" + string(rune('A'+i/26)) + string(rune('a'+i%26)) + "() {\n\t" + body + "\n}\n\n"
	}
	program += "func main() {\n"
	for i := range snippets {
		program += "\tfmt.Println(\"=== " + string(rune('A'+i/26)) + string(rune('a'+i%26)) + "\")\n\texample" +
			string(rune('A'+i/26)) + string(rune('a'+i%26)) + "()\n"
	}
	program += "}\n"
	parts := strings.Split(runReadmeProgram(t, program), "=== ")[1:]
	if len(parts) != len(snippets) {
		t.Fatalf("want %d outputs, got %d", len(snippets), len(parts))
	}
	for i, part := range parts {
		_, got, _ := strings.Cut(part, "\n")
		if got != snippets[i].want {
			t.Errorf("example %d differs\ngot:\n%s\nwant:\n%s\ncode:\n%s", i, got, snippets[i].want, snippets[i].code)
		}
	}
}

// Given go/README.md, when read, then each function of docs/pages/functions.md has a section.
func TestReadmeHasASectionForEachFunction(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	for _, name := range []string{
		"Words", "TableauBitsLen", "TableauSignsLen", "IsSymplectic", "NewPauli", "PauliIdentity", "Weight",
		"NewSupport", "Product", "Commutes", "SymplecticInnerProduct", "ParsePauli", "WritePauli", "ParseTableau",
		"WriteTableau", "ApplyH", "ApplyS", "ApplySDag", "ApplyX", "ApplyY", "ApplyZ", "ApplyCx", "ApplyCz",
		"ApplySwap", "ApplyGate", "ApplyCircuit", "Conjugate", "Compose", "Inverse", "SynthesisBound",
		"Synthesize", "RandomClifford",
	} {
		section := "\n### `" + name + "`\n"
		_, rest, ok := strings.Cut(page, section)
		if !ok {
			t.Errorf("no section for %s", name)
			continue
		}
		rest, _, _ = strings.Cut(rest, "\n### ")
		for _, label := range []string{"**In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"} {
			if !strings.Contains(rest, label) {
				t.Errorf("section %s has no %s", name, label)
			}
		}
	}
	for _, heading := range []string{"Install", "Quick start", "Functions", "Errors", "Number types", "Accuracy", "Release notes", "Help", "Technical notes"} {
		if !strings.Contains(page, "\n## "+heading+"\n") {
			t.Errorf("missing heading %s", heading)
		}
	}
}
