package rounding

import (
	"os"
	"regexp"
	"strings"
	"testing"
)

func readDoc(t *testing.T) string {
	t.Helper()
	b, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func readExample(t *testing.T) string {
	t.Helper()
	b, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// codeBlocks returns the bodies of the fenced blocks with the given language.
func codeBlocks(doc, lang string) []string {
	re := regexp.MustCompile("(?s)```" + lang + "\n(.*?)```")
	found := re.FindAllStringSubmatch(doc, -1)
	out := make([]string, 0, len(found))
	for _, m := range found {
		out = append(out, m[1])
	}
	return out
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readDoc(t)
	example := readExample(t)
	goBlocks := strings.Join(codeBlocks(doc, "go"), "\n")

	// The marked code parts, indentation removed.
	parts := regexp.MustCompile(`(?s)// docs:start\n(.*?)// docs:end`).FindAllStringSubmatch(example, -1)
	if len(parts) != 2 {
		t.Fatalf("example_test.go has %d marked parts, want 2", len(parts))
	}
	for _, p := range parts {
		raw := strings.Split(strings.TrimRight(p[1], "\n"), "\n")
		lines := make([]string, 0, len(raw))
		for _, l := range raw {
			lines = append(lines, strings.TrimLeft(l, "\t "))
		}
		for _, l := range lines {
			if !strings.Contains(goBlocks, l) {
				t.Errorf("the line %q of the example is not in a go block of docs/go.md", l)
			}
		}
		if !strings.Contains(strings.ReplaceAll(goBlocks, "\t", ""), strings.Join(lines, "\n")) {
			t.Errorf("the code part starting %q is not in a go block of docs/go.md", lines[0])
		}
	}

	// The Output lines of the marked examples.
	var want []string
	for _, fn := range regexp.MustCompile(`(?s)\nfunc (ExampleRoundDecimals|Example_errors)\(\) \{.*?\n\}\n`).FindAllString(example, -1) {
		_, out, ok := strings.Cut(fn, "// Output:\n")
		if !ok {
			t.Fatal("a marked example has no Output block")
		}
		for _, l := range strings.Split(strings.TrimRight(strings.SplitN(out, "\n}", 2)[0], "\n"), "\n") {
			want = append(want, strings.TrimPrefix(strings.TrimSpace(l), "// "))
		}
	}
	_, after, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->")
	if !ok {
		t.Fatal("docs/go.md has no expected-output marker")
	}
	blocks := codeBlocks(after, "text")
	if len(blocks) == 0 {
		t.Fatal("no text block after the marker")
	}
	got := strings.Split(strings.TrimRight(blocks[0], "\n"), "\n")
	for i, w := range want {
		switch {
		case i >= len(got):
			t.Errorf("output line %d is missing in docs/go.md: want %q", i+1, w)
		case got[i] != w:
			t.Errorf("output line %d differs: docs/go.md has %q, the example has %q", i+1, got[i], w)
		}
	}
	if len(got) > len(want) {
		t.Errorf("docs/go.md has %d output lines, the example has %d", len(got), len(want))
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readDoc(t)
	for _, name := range []string{
		"RoundDecimals", "RoundSignificant", "WriteFixed",
		"WriteScientific", "RoundToMultiple", "DivideRounded",
	} {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("docs/go.md has a TODO")
	}
}
