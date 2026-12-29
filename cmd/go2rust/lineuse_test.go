package main

import (
	"bytes"
	"crypto/sha256"
	"fmt"
	"go/ast"
	"go/printer"
	"go/token"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
	"sync"
	"testing"

	"golang.org/x/tools/go/packages"
)

func TestOnlyProgramsThatCanAskForLinesCarryThem(t *testing.T) {
	const program = "package main\n\nimport (\n%s)\n\n%s\n"
	for _, test := range []struct {
		name, imports, body string
		lines               bool
	}{
		{"a crash", "", "func main() { panic(1) }", false},
		{"printing", `"fmt"`, "func main() { fmt.Printf(\"%v %d\\n\", struct{ a []int }{[]int{1}}, map[string]int{\"a\": 1}) }", false},
		{"a caught panic", `"fmt"`, "func main() {\n\tdefer func() { fmt.Println(recover()) }()\n\tvar m map[int]int\n\tm[1] = 1\n}", false},
		{"runtime calls that give no line", `"runtime"`, "func main() { runtime.GC(); println(runtime.NumGoroutine()) }", false},
		{"a lookup in the program's own function that nothing calls", `"runtime"`, "func main() {}\n\nfunc unused() { runtime.Caller(0) }", true},
		{"Caller", `"runtime"`, "func main() { _, _, line, _ := runtime.Caller(0); println(line) }", true},
		{"Callers", `"runtime"`, "func main() { println(runtime.Callers(0, make([]uintptr, 9))) }", true},
		{"a function's name", `"runtime"`, "func main() { println(runtime.FuncForPC(1) == nil) }", true},
		{"a stack", `"runtime/debug"`, "func main() { debug.PrintStack() }", true},
		{"a lookup as a value", `"runtime"`, "var ask = runtime.Caller\n\nfunc main() { _, _, line, _ := ask(0); println(line) }", true},
		{"a log", `"log"`, "func main() { log.Print(1) }", false},
		{"a log without lines", `"log"; "os"`, "func main() { log.SetFlags(log.LstdFlags | log.Lmsgprefix); log.New(os.Stdout, \"\", 0).Print(1) }", false},
		{"a log with lines", `"log"`, "func main() { log.SetFlags(log.Lshortfile); log.Print(1) }", true},
		{"a new log with lines", `"log"; "os"`, "func main() { log.New(os.Stdout, \"\", log.Llongfile).Print(1) }", true},
		{"a log with flags from elsewhere", `"log"; "os"`, "func main() { log.SetFlags(len(os.Args)); log.Print(1) }", true},
		{"a log whose flags are set as a value", `"log"`, "func main() { set := log.SetFlags; set(2); log.Print(1) }", true},
		{"a log whose flags are set through an interface", `"log"`, "func main() { var l interface{ SetFlags(int) } = log.Default(); l.SetFlags(2); log.Print(1) }", true},
		{"a log whose flags are set through a type parameter", `"log"`, "func set[T interface{ SetFlags(int) }](l T) { l.SetFlags(2) }\n\nfunc main() { set(log.Default()); log.Print(1) }", true},
		{"a structured log", `"log/slog"`, "func main() { slog.Info(\"a\") }", true},
		{"reflect's types, whose methods share names with its values'", `"reflect"`, "func main() { println(reflect.TypeFor[int]().Name()) }", true},
		{"reflect's values", `"reflect"`, "func main() { println(reflect.ValueOf(1).Bool()) }", true},
		{"a package that uses reflect's values", `"encoding/json"`, "func main() { b, _ := json.Marshal(1); println(len(b)) }", true},
	} {
		t.Run(test.name, func(t *testing.T) {
			files := map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": fmt.Sprintf(program, strings.ReplaceAll(test.imports, "; ", "\n")+"\n", test.body)}
			out := filepath.Join(t.TempDir(), "out")
			if _, err := printedBy(t, func() error {
				return runWhole(writeModule(t, files), out, savedForTests, []string{"linux/amd64"}, false)
			}); err != nil {
				t.Fatal(err)
			}
			var tables []string
			for name := range readTree(t, out) {
				if strings.HasSuffix(name, ".lines") || strings.HasPrefix(name, "vendor/go/gort/positions/") || strings.HasPrefix(name, "vendor/go/gort/lines/") {
					tables = append(tables, name)
				}
			}
			if got := len(tables) > 0; got != test.lines {
				t.Errorf("carries the line tables: %t, want %t (%q)", got, test.lines, tables)
			}
		})
	}
}

func TestEveryRuntimeFunctionThatGivesALineIsKnown(t *testing.T) {
	files, err := filepath.Glob("../../rt/src/native/*.rs")
	if err != nil {
		t.Fatal(err)
	}
	asks := regexp.MustCompile(`\bcrate::(lines|func::entry_at)\b`)
	starts := regexp.MustCompile(`(?m)^ *(pub(?:\([a-z]+\))? )?fn (\w+)`)
	for _, file := range files {
		content, err := os.ReadFile(file)
		if err != nil {
			t.Fatal(err)
		}
		text := regexp.MustCompile(`(?m)^ *//.*$`).ReplaceAllString(string(content), "")
		if !asks.MatchString(text) {
			continue
		}
		if filepath.Base(file) != "runtime.rs" {
			t.Errorf("%s reads the line tables, and only package runtime is known to", file)
			continue
		}
		bodies, public := map[string]string{}, map[string]bool{}
		found := starts.FindAllStringSubmatchIndex(text, -1)
		for i, at := range found {
			end := len(text)
			if i+1 < len(found) {
				end = found[i+1][0]
			}
			name := text[at[4]:at[5]]
			bodies[name] += text[at[5]:end]
			public[name] = public[name] || at[2] >= 0
		}
		reads := map[string]bool{}
		for before := -1; before != len(reads); {
			before = len(reads)
			for name, body := range bodies {
				if asks.MatchString(body) || slices.ContainsFunc(slices.Collect(maps.Keys(reads)), func(read string) bool {
					return regexp.MustCompile(`\b` + read + `\(`).MatchString(body)
				}) {
					reads[name] = true
				}
			}
		}
		readBy := map[string]bool{"CallersFrames": true}
		afterALookup := map[string]bool{"Name": true, "FileLine": true, "Next": true}
		for name := range reads {
			if public[name] && !givesLines[name] && !afterALookup[name] {
				t.Errorf("runtime's %s reads the line tables, and a program that calls it would lose them", name)
			}
		}
		for name := range givesLines {
			if !reads[name] && !readBy[name] {
				t.Errorf("runtime's %s doesn't read the line tables", name)
			}
		}
	}
}

func TestWhatNeedsNoLinesIsAsItWasRead(t *testing.T) {
	const byKind = "each method of a reflect.Value here follows a check of its kind, so none can panic with the name of the method"
	reasons := map[string]struct {
		mentions *regexp.Regexp
		reason   string
		source   string
	}{
		"fmt":              {regexp.MustCompile(`\breflect\.|\breflectWithString\b`), byKind, "0b0654c2cca3"},
		"internal/fmtsort": {regexp.MustCompile(`\breflect\.`), byKind, "e2536b64c48b"},
		"log":              {regexp.MustCompile(`\bruntime\.|\bflag\b`), "it asks for a line only when the flags have Llongfile or Lshortfile, and only New and SetFlags set them", "f1816cc4704a"},
	}
	pkgs, err := load(packages.NeedName|packages.NeedSyntax|packages.NeedFiles|packages.NeedCompiledGoFiles|packages.NeedTypes, ".", "linux/amd64", parseBuildFlags(""), slices.Sorted(maps.Keys(reasons)), &sync.Map{})
	if err != nil {
		t.Fatal(err)
	}
	for _, p := range pkgs {
		why := reasons[p.PkgPath]
		var read []string
		for _, f := range p.Syntax {
			for _, d := range f.Decls {
				if imports, ok := d.(*ast.GenDecl); ok && imports.Tok == token.IMPORT {
					continue
				}
				switch d := d.(type) {
				case *ast.FuncDecl:
					d.Doc = nil
				case *ast.GenDecl:
					d.Doc = nil
				}
				var text bytes.Buffer
				if err := printer.Fprint(&text, token.NewFileSet(), d); err != nil {
					t.Fatal(err)
				}
				if why.mentions.Match(text.Bytes()) {
					read = append(read, text.String())
				}
			}
		}
		slices.Sort(read)
		if source := fmt.Sprintf("%x", sha256.Sum256([]byte(strings.Join(read, "\n"))))[:12]; source != why.source {
			t.Errorf("%s: Go's source is %q and not the %q it was read as: does this still hold? %s", p.PkgPath, source, why.source, why.reason)
		}
	}
}

func TestALookupWithoutLinesFindsNothingAndGoesOn(t *testing.T) {
	lookups := givesLines
	givesLines = nil
	checksKindsFirst["program"] = true
	restore := sync.OnceFunc(func() {
		givesLines = lookups
		delete(checksKindsFirst, "program")
	})
	defer restore()
	module := writeModule(t, map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": `package main

import (
	"fmt"
	"reflect"
	"runtime"
)

func main() {
	_, file, line, ok := runtime.Caller(0)
	fmt.Printf("%q %d %t\n", file, line, ok)
	pcs := make([]uintptr, 9)
	fmt.Println(runtime.Callers(0, pcs))
	frame, more := runtime.CallersFrames(pcs).Next()
	fmt.Printf("%q %d %t\n", frame.Function, frame.Line, more)
	fmt.Println(runtime.FuncForPC(reflect.ValueOf(main).Pointer()) == nil, runtime.FuncForPC(0).Name() == "")
	stack := make([]byte, 99)
	fmt.Printf("%q\n", stack[:runtime.Stack(stack, false)])
	func() {
		defer func() { fmt.Println(recover()) }()
		reflect.ValueOf(1).Bool()
	}()
	go func() { defer func() { recover() }(); panic(1) }()
	fmt.Println(reflect.ValueOf(main).Pointer() != 0)
	panic("the end")
}
`})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error {
		return runWhole(module, out, savedForTests, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(err)
	}
	restore()
	t.Parallel()
	run := exec.Command("cargo", "run", "--quiet", "--target-dir", "target")
	run.Dir = out
	var printed, said bytes.Buffer
	run.Stdout, run.Stderr = &printed, &said
	err := run.Run()
	if run.ProcessState == nil || run.ProcessState.ExitCode() != 2 {
		t.Errorf("it ended with %v, want 2\n%s", err, said.String())
	}
	const want = `"" 0 false
0
"" 0 false
true true
"goroutine 1 [running]:\n"
reflect: call of unknown method on int Value
true
`
	if printed.String() != want {
		t.Errorf("printed:\n%s\nwant:\n%s", printed.String(), want)
	}
	if !strings.HasPrefix(said.String(), "panic: the end\n\ngoroutine 1 [running]:\n") {
		t.Errorf("the crash says:\n%s", said.String())
	}
}
