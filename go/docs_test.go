package cgt

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func docsGoText(t *testing.T) string {
	t.Helper()
	return string(repoFile(t, "docs/go.md"))
}

func docsGoParse(t *testing.T, name string) (*token.FileSet, *ast.File) {
	t.Helper()
	set := token.NewFileSet()
	file, err := parser.ParseFile(set, name, nil, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	return set, file
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docsGoText(t)
	_, file := docsGoParse(t, "wythoff_test.go")
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			literal, ok := node.(*ast.CompositeLit)
			if !ok {
				return true
			}
			if _, ok := literal.Type.(*ast.MapType); !ok {
				return true
			}
			for _, element := range literal.Elts {
				pair, ok := element.(*ast.KeyValueExpr)
				if !ok {
					continue
				}
				name, ok := pair.Value.(*ast.Ident)
				if !ok {
					continue
				}
				count++
				if !strings.Contains(doc, "`"+name.Name+"`") {
					t.Errorf("docs/go.md does not name %s", name.Name)
				}
			}
			return false
		})
	}
	if count != 37 {
		t.Fatalf("function map has %d names, want 37", count)
	}
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := docsGoText(t)
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results", "Tests", "Example"} {
		if !strings.Contains(doc, "\n## "+section+"\n") {
			t.Errorf("docs/go.md lacks section %s", section)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("docs/go.md contains TODO")
	}
	examples, err := fs.ReadFile(os.DirFS("."), "example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	set, file := docsGoParse(t, "example_test.go")
	var output []string
	marked := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok {
			continue
		}
		body := string(examples[set.Position(fn.Pos()).Offset:set.Position(fn.End()).Offset])
		_, rest, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		marked++
		code, rest, found := strings.Cut(rest, "\t// docs:end")
		if !found {
			t.Fatalf("%s lacks docs:end", fn.Name.Name)
		}
		code = strings.TrimSuffix(strings.ReplaceAll(code, "\n\t", "\n"), "\n")
		code = strings.TrimPrefix(code, "\t")
		if !strings.Contains(doc, "```go\n"+code+"\n```") {
			t.Errorf("docs/go.md lacks marked code of %s", fn.Name.Name)
		}
		_, rest, found = strings.Cut(rest, "// Output:\n")
		if !found {
			t.Fatalf("%s lacks Output", fn.Name.Name)
		}
		for _, line := range strings.Split(rest, "\n") {
			line = strings.TrimPrefix(line, "\t")
			if text, ok := strings.CutPrefix(line, "// "); ok {
				output = append(output, text)
			}
		}
	}
	if marked != 2 {
		t.Fatalf("found %d marked examples, want 2", marked)
	}
	docsGoCheckOutput(t, doc, output)
}

func docsGoCheckOutput(t *testing.T, doc string, want []string) {
	t.Helper()
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	prefix, rest, ok := strings.Cut(doc, marker)
	if !ok {
		t.Fatal("docs/go.md lacks expected output block")
	}
	block, _, ok := strings.Cut(rest, "\n```")
	if !ok {
		t.Fatal("docs/go.md has an unclosed output block")
	}
	got := strings.Split(block, "\n")
	line := strings.Count(prefix+marker, "\n") + 1
	for i := 0; i < max(len(got), len(want)); i++ {
		if i >= len(got) || i >= len(want) {
			t.Errorf("docs/go.md:%d: output has %d lines, want %d", line+i, len(got), len(want))
			break
		}
		if got[i] != want[i] {
			t.Errorf("docs/go.md:%d: output = %q, want %q", line+i, got[i], want[i])
		}
	}
}

func goFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestReadmeSectionsInOrder(t *testing.T) {
	text := goFile(t, "README.md")
	head := "# cgt\n\n[![Go Reference](https://pkg.go.dev/badge/ricemath.com/cgt.svg)](https://pkg.go.dev/ricemath.com/cgt)\n"
	if !strings.HasPrefix(text, head) {
		t.Error("go/README.md lacks the title and badge")
	}
	pos := 0
	for _, name := range []string{"Install", "Example", "Functions", "Errors", "Accuracy", "Versions", "Documentation", "Licence"} {
		i := strings.Index(text[pos:], "\n## "+name+"\n")
		if i < 0 {
			t.Fatalf("go/README.md lacks section %s in order", name)
		}
		pos += i + 1
	}
}

// readmeBlock returns the body of the first fenced block with the given tag
// and the line number of its first body line.
func readmeBlock(t *testing.T, text, tag string) (body string, line int) {
	t.Helper()
	marker := "```" + tag + "\n"
	i := strings.Index(text, marker)
	if i < 0 {
		t.Fatalf("go/README.md lacks a %s block", tag)
	}
	body, _, ok := strings.Cut(text[i+len(marker):], "```")
	if !ok {
		t.Fatalf("go/README.md has an unclosed %s block", tag)
	}
	return strings.TrimSuffix(body, "\n"), strings.Count(text[:i], "\n") + 2
}

func TestReadmeExampleMatches(t *testing.T) {
	examples := goFile(t, "example_test.go")
	_, rest, _ := strings.Cut(examples, "// docs:start\n")
	code, rest, ok := strings.Cut(rest, "\t// docs:end")
	if !ok {
		t.Fatal("example_test.go lacks a marked example")
	}
	code = strings.TrimSuffix(strings.ReplaceAll(code, "\n\t", "\n"), "\n")
	code = strings.TrimPrefix(code, "\t")
	var want []string
	_, rest, _ = strings.Cut(rest, "// Output:\n")
	for _, line := range strings.Split(rest, "\n") {
		text, isOut := strings.CutPrefix(strings.TrimPrefix(line, "\t"), "// ")
		if !isOut {
			break
		}
		want = append(want, text)
	}
	readme := goFile(t, "README.md")
	goBlock, _ := readmeBlock(t, readme, "go")
	_, body, ok := strings.Cut(goBlock, "func main() {\n")
	if !ok {
		t.Fatal("go/README.md go block lacks func main")
	}
	body = strings.TrimSuffix(body, "\n}")
	body = strings.ReplaceAll(body, "\n\t", "\n")
	body = strings.TrimPrefix(body, "\t")
	if body != code {
		t.Errorf("go/README.md example differs from example_test.go:\n%s\nwant:\n%s", body, code)
	}
	out, line := readmeBlock(t, readme, "text")
	got := strings.Split(out, "\n")
	for i := 0; i < max(len(got), len(want)); i++ {
		if i >= len(got) || i >= len(want) {
			t.Errorf("go/README.md:%d: output has %d lines, want %d", line+i, len(got), len(want))
			break
		}
		if got[i] != want[i] {
			t.Errorf("go/README.md:%d: output = %q, want %q", line+i, got[i], want[i])
		}
	}
}

func TestGoDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(goFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(filepath.FromSlash(target)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	text := goFile(t, "CHANGELOG.md")
	match := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if match == nil {
		t.Fatal("go/CHANGELOG.md has no version heading")
	}
	if match[1] != Version {
		t.Errorf("go/CHANGELOG.md top version = %q, want %q", match[1], Version)
	}
	if !strings.Contains(text, "`go/v"+Version+"`") {
		t.Errorf("go/CHANGELOG.md does not name the tag go/v%s", Version)
	}
}

func TestNoReplaceLineInGoFolder(t *testing.T) {
	bad := []string{"replace " + "ricemath.com/cgt", "github.com/ricemath/ricemath-cgt-" + "rust/go"}
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		if d.Name() != "go.mod" && !strings.HasSuffix(path, ".md") && !strings.HasSuffix(path, ".go") {
			return nil
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		for _, text := range bad {
			if strings.Contains(string(data), text) {
				t.Errorf("%s names %q", path, text)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
