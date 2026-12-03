package pauli

import (
	"fmt"
	exampledoc "go/doc"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(must(os.ReadFile("../docs/go.md")))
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
	doc := string(must(os.ReadFile("../docs/go.md")))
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
