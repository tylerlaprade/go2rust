package main

import (
	"fmt"
	"go/ast"
	"go/scanner"
	"go/token"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

var (
	rustComment     = regexp.MustCompile(`//[^\n]*`)
	writtenByTheWay = regexp.MustCompile("^(?:Translated from Go by go2rust\\.|```(?:text)?)$")
)

func goCommentLines(t *testing.T, path string) map[string]int {
	t.Helper()
	src, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	lines := map[string]int{}
	fset := token.NewFileSet()
	var s scanner.Scanner
	s.Init(fset.AddFile(path, -1, len(src)), src, nil, scanner.ScanComments)
	for {
		_, tok, text := s.Scan()
		if tok == token.EOF {
			return lines
		}
		if tok != token.COMMENT {
			continue
		}
		if body, ok := strings.CutPrefix(text, "//"); ok {
			lines[strings.TrimSpace(body)]++
			continue
		}
		for _, line := range strings.Split(strings.TrimSuffix(strings.TrimPrefix(text, "/*"), "*/"), "\n") {
			lines[strings.TrimSpace(line)]++
		}
	}
}

func rustCommentLines(t *testing.T, path string) map[string]int {
	t.Helper()
	text, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	lines := map[string]int{}
	for _, comment := range rustComment.FindAllString(string(text), -1) {
		body := strings.TrimPrefix(comment, "//")
		if strings.HasPrefix(body, "/") || strings.HasPrefix(body, "!") {
			body = body[1:]
		}
		lines[strings.TrimSpace(body)]++
	}
	return lines
}

func missingComments(goLines, rustLines map[string]int) []string {
	var missing []string
	for line, times := range goLines {
		if line != "" && rustLines[line] < times {
			missing = append(missing, line)
		}
	}
	return missing
}

func TestCommittedRustKeepsEveryGoComment(t *testing.T) {
	programs, err := filepath.Glob("testdata/readable/*")
	if err != nil || len(programs) == 0 {
		t.Fatalf("no programs in testdata/readable: %v", err)
	}
	for _, program := range programs {
		err := filepath.WalkDir(program, func(path string, d fs.DirEntry, err error) error {
			if err != nil {
				return err
			}
			if d.IsDir() && path == filepath.Join(program, "rust") {
				return filepath.SkipDir
			}
			if d.IsDir() || filepath.Ext(path) != ".go" {
				return nil
			}
			rel, err := filepath.Rel(program, path)
			if err != nil {
				return err
			}
			rust := filepath.Join(program, "rust", strings.TrimSuffix(rel, ".go")+"_go.rs")
			for _, line := range missingComments(goCommentLines(t, path), rustCommentLines(t, rust)) {
				t.Errorf("%s has no comment %q, which %s has", rust, line, path)
			}
			return nil
		})
		if err != nil {
			t.Fatal(err)
		}
	}
}

func TestEveryGoCommentReachesTheRust(t *testing.T) {
	src, _ := filepath.Abs("testdata/comments")
	translate := func() map[string]string {
		tmp := t.TempDir()
		out := filepath.Join(tmp, "out")
		if err := run(src, out, "", filepath.Join(tmp, "cache"), everyTarget); err != nil {
			t.Fatal(err)
		}
		return map[string]string{
			"main.go":          filepath.Join(out, "main_go.rs"),
			"system_darwin.go": filepath.Join(out, "system_darwin_go.rs"),
			"system_linux.go":  filepath.Join(out, "system_linux_go.rs"),
		}
	}
	files := translate()
	again := translate()
	texts := map[string]string{}
	for goFile, rustFile := range files {
		goLines, rustLines := goCommentLines(t, filepath.Join(src, goFile)), rustCommentLines(t, rustFile)
		for _, line := range missingComments(goLines, rustLines) {
			t.Errorf("the Rust of %s has no comment %q", goFile, line)
		}
		for line, times := range rustLines {
			if line != "" && !writtenByTheWay.MatchString(line) && times > goLines[line] {
				t.Errorf("the Rust of %s has the comment %q %d times, and the Go %d", goFile, line, times, goLines[line])
			}
		}
		text, err := os.ReadFile(rustFile)
		if err != nil {
			t.Fatal(err)
		}
		second, err := os.ReadFile(again[goFile])
		if err != nil {
			t.Fatal(err)
		}
		if string(text) != string(second) {
			t.Errorf("translating %s twice wrote different Rust", goFile)
		}
		texts[goFile] = string(text)
		if code := rustComment.ReplaceAllString(string(text), ""); strings.Contains(code, "/*") {
			t.Errorf("the Rust of %s has a block comment, which nests in Rust and not in Go", goFile)
		}
	}
	for _, tt := range []struct {
		file, what, rust string
		want             bool
	}{
		{"main.go", "the package comment as the module's documentation", `(?m)^//! Package main holds a comment in every place Go allows one\.$`, true},
		{"main.go", "an indented example fenced as text, which cargo test does not compile", "(?m)^//! ```text\n//! total := add\\(1, 2\\)\n//! println\\(total\\)\n//! ```$", true},
		{"main.go", "a header above the package clause as plain comments", `(?m)^// Copyright line: a header`, true},
		{"main.go", "a build line as it was", `(?m)^//go:build !skip_comments$`, true},
		{"main.go", "a type's doc comment as Rust documentation", `(?m)^/// Celsius is a temperature\.$`, true},
		{"main.go", "a field's doc comment as Rust documentation", `(?m)^    /// Station names where it was taken\.$`, true},
		{"main.go", "a comment beside a field still beside it", `pub Degrees: Celsius, // beside a field\n`, true},
		{"main.go", "a comment beside a slice literal's element still beside it", `GoString::lit\("north"\), // beside the first element\n\s*// above the second element\n\s*GoString::lit\(`, true},
		{"main.go", "a comment beside a struct literal's field still beside it", `Station: GoString::lit\("north"\), // beside a struct literal's field\n\s*// above a struct literal's field\n\s*Degrees: `, true},
		{"main.go", "comments around a map literal's entry still around it", `// above a map literal's entry\n\s*\(\n?\s*GoString::lit\("north"\),[^/]*\), // beside a map literal's entry\n`, true},
		{"main.go", "comments around an array literal's element still around it", `// above an array literal's element\n\s*\w+\[3\] = 9isize; // beside an array literal's element\n\s*// after an array literal's last element\n`, true},
		{"main.go", "a comment above a short element still above it", `1isize,\n\s*// above a short element\n\s*2isize`, true},
		{"main.go", "comments between appended values still between them", `// beside an appended slice\n\s*3isize, // beside an appended value\n\s*// above an appended value\n\s*4isize`, true},
		{"main.go", "comments between a call's arguments still between them", `sum\(\n\s*// above a first argument\n\s*5isize,\n\s*variadic!\[\n\s*// above a variadic argument\n\s*6isize,\s*7isize, // beside an argument on a shared line\n {12}// before the arguments close\n {8}\]`, true},
		{"main.go", "a comment beside an argument of several lines still beside it", `\(\), // beside an argument of several lines\n\s*3isize`, true},
		{"main.go", "a comment beside a printed value still beside it", `total[^\n]*, // beside a printed value\n`, true},
		{"main.go", "comments between compared values still between them", `total, // beside a compared value\n\s*// above a compared value\n\s*8isize`, true},
		{"main.go", "comments in a go statement's call still between its arguments", `1isize, // beside a call's first argument\n\s*// above a call's second argument\n\s*2isize`, true},
		{"main.go", "a comment beside a statement still beside it", `; // beside a return\n`, true},
		{"main.go", "a constant's doc comment as Rust documentation", `(?m)^/// MaxReadings is a single constant with a doc comment\.\npub const MaxReadings`, true},
		{"main.go", "a method's doc comment as Rust documentation", `(?m)^    /// Zebra implements Describer\.$`, true},
		{"main.go", "a directive in a doc comment as a plain line", `(?m)^\s*//go:noinline$`, true},
		{"main.go", "a directive as Rust documentation", `///\s*go:noinline`, false},
		{"main.go", "three slashes in a statement's comment as Rust documentation", `(?m)^\s*/// three slashes`, false},
		{"main.go", "three slashes kept as text", `(?m)^\s*// / three slashes in Go are not a Rust doc comment$`, true},
		{"main.go", "a slash, a slash and a bang as the module's documentation", `(?m)^\s*//! nor is`, false},
		{"main.go", "a mark left in the Rust", "\x01", false},
		{"main.go", "a doc comment that holds a fence as Rust documentation", `/// Pair is declared in a group of types`, false},
		{"main.go", "a doc comment that holds a fence as plain comments", `(?m)^// Pair is declared in a group of types\.$`, true},
		{"system_linux.go", "a system-only file's function documented", `(?m)^/// system names the system: this is the Linux one\.$`, true},
		{"system_darwin.go", "a system-only file's function documented", `(?m)^/// system names the system: this is the macOS one\.$`, true},
	} {
		if found := regexp.MustCompile(tt.rust).MatchString(texts[tt.file]); found != tt.want {
			t.Errorf("the Rust of %s: %s: found %v, want %v", tt.file, tt.what, found, tt.want)
		}
	}
}

func TestADocCommentReadsAsRustDocumentation(t *testing.T) {
	doc := `// Shapes doubles a number:
//
//	shapes [flags]
//
// The flags are:
//
//	-v
//		Print more.
//
//	-n	a count
//
// It has a list:
//   - the first item
//   - the second item, which goes on
//     over another line
//  1. a number, which goes on
//     too
//
// Then text	with a tab.
//    three spaces
//     four spaces
//go:noinline
`
	want := `/// Shapes doubles a number:
///
/// ~~~text
/// shapes [flags]
/// ~~~
///
/// The flags are:
///
/// ~~~text
/// -v
///     Print more.
///
/// -n  a count
/// ~~~
///
/// It has a list:
///   - the first item
///   - the second item, which goes on
///     over another line
///  1. a number, which goes on
///     too
///
/// Then text   with a tab.
///    three spaces
/// ~~~text
/// four spaces
/// ~~~
//go:noinline
`
	c := &goComment{}
	for _, line := range strings.Split(strings.TrimSuffix(doc, "\n"), "\n") {
		c.lines = append(c.lines, &ast.Comment{Text: line})
	}
	if got := strings.ReplaceAll(c.rust("///"), "```", "~~~"); got != want {
		t.Errorf("the doc comment became\n%s\nwant\n%s", got, want)
	}
	if got := c.rust("//"); got != doc {
		t.Errorf("the plain comment became\n%s\nwant\n%s", got, doc)
	}
}

func TestADocCommentKeepsTheShapeOfItsExamples(t *testing.T) {
	for doc, want := range map[string]string{
		"- run this:\n\tif ready {\n\t\tstart()\n\t}\n- next": "/// - run this:\n/// ~~~text\n/// if ready {\n///     start()\n/// }\n/// ~~~\n/// - next\n",
		"- use:\n\tjobs:\n\t  - name: a\n\t    run: b":        "/// - use:\n/// ~~~text\n/// jobs:\n///   - name: a\n///     run: b\n/// ~~~\n",
		"  - * * * *\n    not rust at all":                    "///   - * * * *\n///     not rust at all\n",
		"- a\n  - b\n    - c\n      of c\n  - d\n    of d":    "/// - a\n///   - b\n///     - c\n///       of c\n///   - d\n///     of d\n",
	} {
		if got := strings.ReplaceAll(docComment(doc), "```", "~~~"); got != want {
			t.Errorf("the doc comment became\n%s\nwant\n%s", got, want)
		}
	}
}

func docComment(doc string) string {
	c := &goComment{}
	for _, line := range strings.Split(doc, "\n") {
		if line != "" && line[0] != '\t' {
			line = " " + line
		}
		c.lines = append(c.lines, &ast.Comment{Text: "//" + line})
	}
	return c.rust("///")
}

func TestRustdocCompilesNoGoComment(t *testing.T) {
	docs := []string{
		"Every minute is\n\n* * * * *\n    not rust at all",
		"A line:\n\n- - -\n    not rust at all",
		"Every minute is\n\n  - * * * *\n    not rust at all",
		"List:\n\n- run this:\n\tif ready {\n\t\tstart()\n\t}",
		"List:\n\n- # Title\n      not rust at all",
		"List:\n\n-     first bit\n      not rust at all",
		"List:\n\n- item\n    goes on over here",
		"List:\n\n- item\n\tgoes on over here",
		"List:\n\n- item\n  goes on\n    and on",
		"List:\n\n- item\n    - nested goes\n      on here",
		"List:\n\n- item\n          - nested far in\n          - and again\n- next",
		"List:\n\n- 1. both\n        goes on",
		"List:\n  - item\n    goes on\n 10. ten\n     goes on",
		"List:\n\n- run this:\n\tnot rust at all\n\tnot rust again\n- next",
		"List:\n  - item\n\n\tnot rust at all\n\n  - next",
		"Text:\n\n  \tnot rust at all",
		"Math:\n\n- 1 is minus one\n    not rust at all",
		"Text\n* a * b\n\tnot rust at all\n\n\tnot rust again",
		"In\n1999. That year\n    not rust at all",
	}
	var b strings.Builder
	b.WriteString("pub struct Schedules {\n")
	for i, doc := range docs {
		fmt.Fprintf(&b, "%spub cron%d: u8,\n", docComment(doc), i)
	}
	b.WriteString("}\n")
	dir := writeModule(t, map[string]string{
		"Cargo.toml": "[package]\nname = \"documented\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
		"src/lib.rs": b.String(),
	})
	doctests := exec.Command("rustdoc", "--test", "--edition", "2024", "src/lib.rs")
	doctests.Dir = dir
	if out, err := doctests.CombinedOutput(); err != nil || !strings.Contains(string(out), "running 0 tests") {
		t.Errorf("%v\n%s\n%s", err, out, b.String())
	}
	clippyAcceptsDocs(t, dir)
}

var docCommentLint = regexp.MustCompile(`index\.html#(?:doc_|\w+_in_doc|\w*doc_comment)\w*`)

func clippyAcceptsDocs(t *testing.T, dir string) {
	t.Helper()
	clippy := exec.Command("cargo", "clippy", "--quiet")
	clippy.Dir = dir
	out, err := clippy.CombinedOutput()
	if docCommentLint.Match(out) || err != nil && !strings.Contains(string(out), "index.html#") {
		t.Errorf("%v\n%s", err, out)
	}
}

func TestClippyAcceptsDocComments(t *testing.T) {
	src, out := writeModule(t, map[string]string{
		"go.mod": "module example.org/documented\n\ngo 1.27\n",
		"main.go": `// Documented prints a number:
//
//	documented [flags]
//		-n	a count
package main

import "fmt"

// double doubles n:
//   - it adds n
//     to itself
//
//	double(2) == 4
//
// Then text	with a tab.
func double(n int) int { return n + n }

type pair struct {
	// a is first:
	//
	//	a = 1
	a int
}

func main() {
	p := pair{a: 2}
	fmt.Println(double(p.a))
}
`,
	}), filepath.Join(t.TempDir(), "out")
	if printed, err := printedBy(t, func() error {
		return runWhole(src, out, t.TempDir(), []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(printed, err)
	}
	clippyAcceptsDocs(t, out)
}

func TestCommentsShowTextDirectionCharacters(t *testing.T) {
	program := func(start string) map[string]string {
		return map[string]string{
			"go.mod": "module example.org/directions\n\ngo 1.27\n",
			"main.go": strings.NewReplacer("RIGHT", "\u202e", "LEFT", "\u2066", "END", "\u2069").Replace(`// A comment above the package with RIGHT.
package main

import "fmt"

// title has LEFT in its doc comment.
const title = "title"

/*
A block with RIGHT in it,
and END on its second line.
*/
func show(s string) {
	fmt.Println(s) // beside, with LEFT
}

func main() {
	// Above, with END.
	` + start + `show(title)
	/* inside RIGHT a line */
	if title != "" {
		// Alone, with RIGHT and END.
	}
}
`),
		}
	}
	plainly := writeModule(t, program(""))
	plainProgramsMatchGo(t, map[string]string{"directions": plainly}, "dev")
	for kind, src := range map[string]string{"plain": plainly, "with the library": writeModule(t, program("go "))} {
		out := filepath.Join(t.TempDir(), "out")
		if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, nil, false) }); err != nil {
			t.Fatal(err)
		}
		var rust strings.Builder
		library := false
		for file, text := range readTree(t, out) {
			if strings.HasPrefix(file, "vendor/") {
				library = true
			} else if strings.HasSuffix(file, ".rs") {
				rust.WriteString(text)
			}
		}
		if library != (kind == "with the library") {
			t.Errorf("the program %s has the library: %v", kind, library)
		}
		if strings.ContainsAny(rust.String(), "\u202e\u2066\u2069") {
			t.Errorf("the program %s has a text-direction character:\n%+q", kind, rust.String())
		}
		for shown, times := range map[string]int{`\u{202e}`: 4, `\u{2066}`: 2, `\u{2069}`: 3} {
			if got := strings.Count(rust.String(), shown); got != times {
				t.Errorf("the program %s shows %s %d times, not %d:\n%s", kind, shown, got, times, rust.String())
			}
		}
	}
}
