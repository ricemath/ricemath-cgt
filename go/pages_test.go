package cgt

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// pageExample is one code block of go/README.md and the text block after it.
type pageExample struct {
	code, want string
	line       int
}

var pageBlocks = regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)```\n")

// pageExamples returns the examples in the part of go/README.md before the technical notes.
func pageExamples(t *testing.T) []pageExample {
	t.Helper()
	text, _, _ := strings.Cut(goFile(t, "README.md"), "\n## Technical notes")
	blocks := pageBlocks.FindAllStringSubmatchIndex(text, -1)
	found := make([]pageExample, 0, len(blocks))
	for _, m := range blocks {
		found = append(found, pageExample{
			code: text[m[2]:m[3]],
			want: strings.TrimSuffix(text[m[4]:m[5]], "\n"),
			line: strings.Count(text[:m[0]], "\n") + 2,
		})
	}
	return found
}

func goTool() string {
	if path, err := exec.LookPath("go"); err == nil {
		return path
	}
	return filepath.Join(os.Getenv("GOROOT"), "bin", "go")
}

// runPageProgram runs a main program in a temporary folder inside this module.
func runPageProgram(t *testing.T, source string) string {
	t.Helper()
	dir, err := os.MkdirTemp(".", "pagecheck")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = os.RemoveAll(dir) }()
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command(goTool(), "run", "./"+filepath.Base(dir)) //nolint:gosec // the test runs a program it wrote itself
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, source)
	}
	return string(out)
}

func TestPageExamplesRunAndMatch(t *testing.T) {
	examples := pageExamples(t)
	if len(examples) < 40 {
		t.Fatalf("go/README.md has %d examples, want at least 40", len(examples))
	}
	var snippets []pageExample
	for _, ex := range examples {
		if strings.HasPrefix(ex.code, "package main\n") {
			if got := strings.TrimSuffix(runPageProgram(t, ex.code), "\n"); got != ex.want {
				t.Errorf("go/README.md:%d: output = %q, want %q", ex.line, got, ex.want)
			}
			continue
		}
		if strings.Contains(ex.code, "cgt.") {
			snippets = append(snippets, ex)
		}
	}
	var body strings.Builder
	for i, ex := range snippets {
		fmt.Fprintf(&body, "\tfmt.Println(\"@@%d\")\n\t{\n%s\n\t}\n", i, ex.code)
	}
	source := "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tcgt \"ricemath.com/cgt\"\n)\n\nvar _ = errors.Is\n\nfunc main() {\n" + body.String() + "}\n"
	got := map[string][]string{}
	var key string
	for _, line := range strings.Split(runPageProgram(t, source), "\n") {
		if name, ok := strings.CutPrefix(line, "@@"); ok {
			key = name
			continue
		}
		got[key] = append(got[key], line)
	}
	for i, ex := range snippets {
		have := strings.TrimRight(strings.Join(got[fmt.Sprint(i)], "\n"), "\n")
		if have != ex.want {
			t.Errorf("go/README.md:%d: output = %q, want %q", ex.line, have, ex.want)
		}
	}
}

func TestPageHasASectionForEveryFunction(t *testing.T) {
	text, _, _ := strings.Cut(goFile(t, "README.md"), "\n## Technical notes")
	names := []string{
		"NimProduct", "NimSquare", "NimPower", "NimInverse", "NimSqrt", "NimTrace", "NimOrder",
		"NimDiscreteLog", "NimIsPrimitive", "NimProduct128", "NimSquare128", "NimPower128",
		"NimInverse128", "NimWinningMove", "MisereNimIsPPosition", "MooreNimIsPPosition",
		"StaircaseNimWinningMove", "LaskerNimGrundy", "LaskerNimIsPPosition", "SubtractionGrundy",
		"SubtractionPeriod", "OctalGrundy", "OctalPeriod", "HexGrundy", "Birthday", "SimplestBetween",
		"SignExpansion", "FromSignExpansion", "CanonicalOptions", "BlueRedStringValue",
		"GreenTreeValue", "GreenGraphValue", "WythoffPair", "IsWythoffPPosition",
		"WythoffWinningMove", "ThermographOfNumber", "NewThermograph", "NewDyadic",
		"DyadicFromInt", "ParseDyadic", "Thermograph.Mast", "Thermograph.Temperature",
		"Thermograph.LeftWall", "Thermograph.RightWall",
	}
	for _, name := range names {
		i := strings.Index(text, "\n### `"+name+"`\n")
		if i < 0 {
			t.Errorf("go/README.md has no section for %s", name)
			continue
		}
		section, _, _ := strings.Cut(text[i+1:], "\n### ")
		for _, label := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
			if !strings.Contains(section, label) {
				t.Errorf("section %s lacks %s", name, label)
			}
		}
	}
}
