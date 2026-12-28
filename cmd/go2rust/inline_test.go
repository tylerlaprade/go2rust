package main

import (
	"fmt"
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

var inlineLine = regexp.MustCompile(`(?m)^[ \t]*#\[inline\]\n`)

func translateWithBudget(t *testing.T, budget int) (cache, out string) {
	t.Helper()
	src, err := filepath.Abs(filepath.Join("testdata", "readable", "inventory"))
	if err != nil {
		t.Fatal(err)
	}
	cache, out = filepath.Join(t.TempDir(), "cache"), filepath.Join(t.TempDir(), "out")
	translators, formatter, err := planForTargets(src, "../../rt", cache, forLinux, true)
	if err != nil {
		t.Fatal(err)
	}
	current := currentCrates(translators)
	for _, tr := range translators {
		tr.inlineBudget = budget
		tr.current = current
		if err := tr.program(out); err != nil {
			t.Fatal(err)
		}
	}
	if err := writeCrates(translators, formatter); err != nil {
		t.Fatal(err)
	}
	return cache, out
}

func rustFiles(t *testing.T, dir string) map[string]string {
	t.Helper()
	files := map[string]string{}
	err := filepath.WalkDir(dir, func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || filepath.Ext(path) != ".rs" {
			return err
		}
		text, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		rel, err := filepath.Rel(dir, path)
		files[rel] = string(text)
		return err
	})
	if err != nil {
		t.Fatal(err)
	}
	return files
}

func TestInlineMarksChangeNoOtherLine(t *testing.T) {
	markedCache, markedOut := translateWithBudget(t, inlineBudget)
	plainCache, plainOut := translateWithBudget(t, -1)
	marks := map[string]int{}
	for where, dirs := range map[string][2]string{"cache": {markedCache, plainCache}, "program": {markedOut, plainOut}} {
		marked, plain := rustFiles(t, dirs[0]), rustFiles(t, dirs[1])
		if len(marked) == 0 || len(marked) != len(plain) {
			t.Fatalf("%s: %d Rust files with marks and %d without", where, len(marked), len(plain))
		}
		for name, text := range marked {
			if n := len(inlineLine.FindAllString(plain[name], -1)); n > 0 {
				t.Fatalf("%s: %s has %d inline marks with marking off, so this test cannot tell whose they are", where, name, n)
			}
			n := len(inlineLine.FindAllString(text, -1))
			if strings.Count(text, "#[inline]") != n {
				t.Errorf("%s: %s has an inline mark that is not a line of its own", where, name)
			}
			if inlineLine.ReplaceAllString(text, "") != plain[name] {
				t.Errorf("%s: %s differs from the unmarked translation in more than its inline marks", where, name)
			}
			switch {
			case where == "program":
				marks["the program's main package"] += n
			case strings.Contains(name, "_inventory_"):
				marks["the program's library packages"] += n
			default:
				marks["the standard library"] += n
			}
		}
	}
	if marks["the program's main package"] != 0 {
		t.Errorf("the main package, which nothing imports, has %d inline marks", marks["the program's main package"])
	}
	for _, where := range []string{"the program's library packages", "the standard library"} {
		if marks[where] == 0 {
			t.Errorf("%s got no inline marks", where)
		}
	}
}

func TestOnlySmallFunctionsThatAreFunctionsAreMarked(t *testing.T) {
	var big strings.Builder
	for i := 0; i < inlineBudget; i++ {
		fmt.Fprintf(&big, "\tx += %d\n", i)
	}
	src := "package p\n\nfunc small(x int) int { return x + 1 }\n\nfunc big(x int) int {\n" + big.String() + "\treturn x\n}\n\nfunc replaced(x int) int { return x }\n\nfunc declared(x int) int\n"
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "p.go", src, 0)
	if err != nil {
		t.Fatal(err)
	}
	declared := map[string]token.Pos{}
	for _, d := range file.Decls {
		declared[d.(*ast.FuncDecl).Name.Name] = d.Pos()
	}
	mark := func(name string) string { return fmt.Sprintf("/*\x01D%d*/\n", declared[name]) }
	rust := mark("small") + "/*\x01P1*/\npub fn small() {}\n" +
		mark("big") + "pub fn big() {}\n" +
		mark("replaced") + "pub use other::replaced;\n" +
		mark("declared") + "pub fn declared() {}\n" +
		mark("small") + "    fn small_again() {}\n" +
		mark("big") + "pub fn sqrt(x: f64) -> f64 {\n    gort::native::math::sqrt(x)\n}\n" +
		mark("declared") + "pub fn Len(x: usize) -> isize {\n    gort::native::math_bits::Len(x)\n}\n" +
		mark("declared") + "pub fn other() {\n    gort::native::time::other()\n}\n"
	got := withInlineMarks(rust, file, inlineBudget)
	want := mark("small") + "#[inline]\n/*\x01P1*/\npub fn small() {}\n" +
		mark("big") + "pub fn big() {}\n" +
		mark("replaced") + "pub use other::replaced;\n" +
		mark("declared") + "pub fn declared() {}\n" +
		mark("small") + "#[inline]\n    fn small_again() {}\n" +
		mark("big") + "#[inline]\npub fn sqrt(x: f64) -> f64 {\n    gort::native::math::sqrt(x)\n}\n" +
		mark("declared") + "#[inline]\npub fn Len(x: usize) -> isize {\n    gort::native::math_bits::Len(x)\n}\n" +
		mark("declared") + "pub fn other() {\n    gort::native::time::other()\n}\n"
	if got != want {
		t.Errorf("marked:\n%q\nwant:\n%q", got, want)
	}
	if off := withInlineMarks(rust, file, -1); off != rust {
		t.Errorf("with no budget the Rust changed:\n%q", off)
	}
}
