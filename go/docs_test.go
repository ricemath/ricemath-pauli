package pauli

import (
	"fmt"
	"go/ast"
	exampledoc "go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := string(must(os.ReadFile("example_test.go")))
	parsed := must(parser.ParseFile(token.NewFileSet(), "example_test.go", source, parser.ParseComments))
	examples := exampledoc.Examples(parsed)
	if len(examples) != 5 {
		t.Fatalf("want five examples, found %d", len(examples))
	}
	for _, example := range examples {
		if example.Output == "" {
			t.Errorf("Example%s has no checked output", example.Name)
		}
	}
	if err := checkDocumentExamples(doc, source); err != nil {
		t.Fatal(err)
	}
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results", "Tests", "Example"} {
		if !strings.Contains(doc, "\n## "+section+"\n") {
			t.Errorf("missing section %s", section)
		}
	}
	if strings.Contains(doc, "TO"+"DO") {
		t.Error("document contains an unfinished item")
	}
	// Given a changed output line, the checker must report its document line.
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, ok := strings.Cut(doc, marker)
	if !ok {
		t.Fatal("missing output marker")
	}
	_, remaining, _ := strings.Cut(after, "\n")
	changed := before + marker + "changed\n" + remaining
	line := strings.Count(before+marker, "\n") + 1
	err := checkDocumentExamples(changed, source)
	if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("docs/go.md:%d:", line)) {
		t.Fatalf("changed output must name line %d: %v", line, err)
	}
}

func checkDocumentExamples(doc, source string) error {
	parts := strings.Split(source, "\t// docs:start\n")
	if len(parts) != 3 {
		return fmt.Errorf("want two marked examples, found %d", len(parts)-1)
	}
	var outputs []string
	for _, part := range parts[1:] {
		code, rest, ok := strings.Cut(part, "\t// docs:end\n")
		if !ok {
			return fmt.Errorf("missing docs:end")
		}
		code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
		if !strings.Contains(doc, "```go\n"+code+"```\n") {
			return fmt.Errorf("marked example missing from a go block: %s", code)
		}
		output, _, ok := strings.Cut(strings.TrimPrefix(rest, "\n"), "\n}")
		if !ok || !strings.HasPrefix(output, "\t// Output:\n") {
			return fmt.Errorf("marked example needs an Output block")
		}
		for _, line := range strings.Split(strings.TrimPrefix(output, "\t// Output:\n"), "\n") {
			outputs = append(outputs, strings.TrimPrefix(line, "\t// "))
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	before, block, ok := strings.Cut(doc, marker)
	if !ok {
		return fmt.Errorf("missing expected output text block")
	}
	actual, _, ok := strings.Cut(block, "\n```")
	if !ok {
		return fmt.Errorf("unclosed expected output text block")
	}
	lines := strings.Split(actual, "\n")
	for i := 0; i < max(len(lines), len(outputs)); i++ {
		got, want := "<missing>", "<missing>"
		if i < len(lines) {
			got = lines[i]
		}
		if i < len(outputs) {
			want = outputs[i]
		}
		if got != want {
			return fmt.Errorf("docs/go.md:%d: output got %q, want %q", strings.Count(before+marker, "\n")+i+1, got, want)
		}
	}
	return nil
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := string(must(os.ReadFile("synthesis_test.go")))
	_, source, ok := strings.Cut(source, "ports := map[string]any{")
	if !ok {
		t.Fatal("missing Rust-to-Go function map")
	}
	source, _, _ = strings.Cut(source, "\n\t}")
	pattern := regexp.MustCompile(`"([a-z_]+)": ([A-Z][A-Za-z]+)`)
	functions := pattern.FindAllStringSubmatch(source, -1)
	if len(functions) != 56 {
		t.Fatalf("want 56 mapped functions, found %d", len(functions))
	}
	for _, function := range functions {
		for _, name := range function[1:] {
			if !strings.Contains(doc, "`"+name+"`") {
				t.Errorf("document does not name %s", name)
			}
		}
	}
}

// Given go/README.md, when read, then its sections come in the order of the page standard.
func TestReadmeSectionsInOrder(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	if !strings.HasPrefix(page, "# ") || !strings.Contains(page, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/pauli.svg)](https://pkg.go.dev/ricemath.com/pauli)") {
		t.Error("missing title or Go Reference badge")
	}
	at := 0
	for _, heading := range []string{"Install", "Quick start", "Functions", "Errors", "Number types", "Accuracy", "Release notes", "Help", "Technical notes"} {
		index := strings.Index(page[at:], "\n## "+heading+"\n")
		if index < 0 {
			t.Fatalf("section %q is missing or out of order", heading)
		}
		at += index + 1
	}
}

// firstMarkedExample gives the code and output lines of the first docs:start part of example_test.go.
func firstMarkedExample(t *testing.T) (code, output string) {
	t.Helper()
	source := string(must(os.ReadFile("example_test.go")))
	_, part, ok := strings.Cut(source, "\t// docs:start\n")
	if !ok {
		t.Fatal("no docs:start marker")
	}
	code, rest, ok := strings.Cut(part, "\t// docs:end\n")
	if !ok {
		t.Fatal("no docs:end marker")
	}
	code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
	body, _, _ := strings.Cut(strings.TrimPrefix(rest, "\n"), "\n}")
	body = strings.TrimPrefix(body, "\t// Output:\n")
	lines := strings.Split(body, "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "\t// ")
	}
	return code, strings.Join(lines, "\n") + "\n"
}

// checkReadmeExample reports the first difference between the README and the example.
func checkReadmeExample(page, code, output string) error {
	re := regexp.MustCompile("(?s)```go\n(package main\n.*?)```\n\n```text\n(.*?)```")
	for _, m := range re.FindAllStringSubmatch(page, -1) {
		program, text := m[1], m[2]
		_, inner, ok := strings.Cut(program, "func main() {\n")
		if !ok {
			continue
		}
		inner = strings.TrimSuffix(inner, "}\n")
		inner = strings.TrimPrefix(strings.ReplaceAll(inner, "\n\t", "\n"), "\t")
		if inner != code {
			continue
		}
		have, want := strings.Split(text, "\n"), strings.Split(output, "\n")
		for i := 0; i < max(len(have), len(want)); i++ {
			got, exp := "<missing>", "<missing>"
			if i < len(have) {
				got = have[i]
			}
			if i < len(want) {
				exp = want[i]
			}
			if got != exp {
				before, _, _ := strings.Cut(page, text)
				line := strings.Count(before, "\n") + i + 1
				return fmt.Errorf("go/README.md:%d: output got %q, want %q", line, got, exp)
			}
		}
		return nil
	}
	return fmt.Errorf("go/README.md has no program with the first marked example")
}

// Given go/README.md, when read, then it holds the first marked example and its output.
func TestReadmeHoldsTheFirstExample(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	code, output := firstMarkedExample(t)
	if err := checkReadmeExample(page, code, output); err != nil {
		t.Fatal(err)
	}
	// Given a changed output line, the check must fail and name the line.
	changed := strings.Replace(page, output, "changed\n", 1)
	err := checkReadmeExample(changed, code, output)
	before, _, _ := strings.Cut(page, output)
	line := strings.Count(before, "\n") + 1
	if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("go/README.md:%d:", line)) {
		t.Fatalf("changed output must name line %d: %v", line, err)
	}
}

// Given the documents of go/, when read, then each link is a file of go/ or starts with https://.
func TestGoDocumentLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(string(must(fs.ReadFile(os.DirFS("."), name))), -1) {
			target, _, _ := strings.Cut(m[1], "#")
			if target == "" || strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, ":") {
				t.Errorf("%s: link %q is neither relative nor https", name, m[1])
			} else if _, err := fs.Stat(os.DirFS("."), target); err != nil {
				t.Errorf("%s: link %q names no file in go/", name, m[1])
			}
		}
	}
}

// Given go/CHANGELOG.md, when read, then its top version equals Version and it names the tag form.
func TestChangelogTopVersion(t *testing.T) {
	log := string(must(os.ReadFile("CHANGELOG.md")))
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(top) < 2 || top[1] != Version {
		t.Errorf("top version %v, want %s", top, Version)
	}
	if !strings.Contains(log, "`go/v"+Version+"`") {
		t.Error("changelog does not name the tag go/v" + Version)
	}
}

// Given the documents and go.mod of go/, when read, then none names a replace line for this module.
func TestNoReplaceText(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md", "CHANGELOG.md", "go.mod", "doc.go"} {
		text := string(must(fs.ReadFile(os.DirFS("."), name)))
		if regexp.MustCompile(`replace\s+ricemath\.com/pauli`).MatchString(text) ||
			strings.Contains(text, "github.com/ricemath/ricemath-pauli-rust/go") {
			t.Errorf("%s names a replace line", name)
		}
	}
}

// Given the public API, when the README is read, then its table names each exported function and type.
func TestReadmeTableNamesPublicAPI(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	_, table, ok := strings.Cut(page, "\n## Functions\n")
	if !ok {
		t.Fatal("missing Functions section")
	}
	table, _, _ = strings.Cut(table, "\n### ")
	files := must(fs.Glob(os.DirFS("."), "*.go"))
	for _, name := range files {
		if strings.HasSuffix(name, "_test.go") {
			continue
		}
		file := must(parser.ParseFile(token.NewFileSet(), name, nil, parser.SkipObjectResolution))
		ast.Inspect(file, func(node ast.Node) bool {
			var name string
			switch decl := node.(type) {
			case *ast.FuncDecl:
				if decl.Recv == nil {
					name = decl.Name.Name
				}
			case *ast.TypeSpec:
				name = decl.Name.Name
			}
			if token.IsExported(name) && !strings.Contains(table, "`"+name+"`") {
				t.Errorf("README.md: Functions table does not name %s", name)
			}
			return true
		})
	}
}
