package main

import (
	"bytes"
	"go/ast"
	"go/parser"
	"go/printer"
	"go/token"
	"strings"
	"testing"
)

// rewriteLogFormatSource type-checks a one-file main package, rewrites its
// print calls of log and returns the result as Go source; ok is false when
// nothing was rewritten.
func rewriteLogFormatSource(t *testing.T, source string) (string, bool) {
	t.Helper()
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "main.go", source, parser.ParseComments)
	if err != nil {
		t.Fatalf("parse: %v", err)
	}
	files := []*ast.File{file}
	ti, err := NewTypeInfo(files, fset)
	if err != nil {
		t.Fatalf("type-check: %v", err)
	}
	out, _, ok := rewriteLogFormatCalls("", files, fset, ti.info, nil)
	if !ok {
		return "", false
	}
	var buf bytes.Buffer
	if err := printer.Fprint(&buf, fset, out[0]); err != nil {
		t.Fatalf("print: %v", err)
	}
	return buf.String(), true
}

func TestLogPrintCallsFormatTheirOperandsWhereTheyAre(t *testing.T) {
	src, ok := rewriteLogFormatSource(t, `package main

import (
	"errors"
	"log"
	"os"
)

type point struct{ x, y int }

func main() {
	err := errors.New("e")
	l := log.New(os.Stdout, "", 0)
	log.Println(err, point{1, 2})
	l.Printf("%v %d", err, 3)
	args := []any{1, "a"}
	log.Fatalln(args...)
	log.Print("already one string")
	l.Panic(err)
}
`)
	if !ok {
		t.Fatal("nothing was rewritten")
	}
	for _, want := range []string{
		`import "fmt"`,
		`log.Print(fmt.Sprintln(err, point{1, 2}))`,
		`l.Print(fmt.Sprintf("%v %d", err, 3))`,
		`log.Fatal(fmt.Sprintln(args...))`,
		`log.Print("already one string")`,
		`l.Panic(fmt.Sprint(err))`,
	} {
		if !strings.Contains(src, want) {
			t.Errorf("missing %q in:\n%s", want, src)
		}
	}
}

func TestLogPrintCallsUseTheFilesNameForFmt(t *testing.T) {
	src, ok := rewriteLogFormatSource(t, `package main

import (
	f "fmt"
	"log"
)

func main() {
	f.Println("x")
	log.Println(1)
}
`)
	if !ok {
		t.Fatal("nothing was rewritten")
	}
	if !strings.Contains(src, `log.Print(f.Sprintln(1))`) || strings.Contains(src, `"fmt"`+"\n\t\"fmt\"") {
		t.Errorf("the rewrite should reach fmt by the file's own name:\n%s", src)
	}

	src, ok = rewriteLogFormatSource(t, `package main

import "log"

func main() {
	fmt := 3
	log.Println(fmt)
}
`)
	if !ok {
		t.Fatal("nothing was rewritten")
	}
	if !strings.Contains(src, `__go2rust_fmt "fmt"`) || !strings.Contains(src, `log.Print(__go2rust_fmt.Sprintln(fmt))`) {
		t.Errorf("a file with its own fmt should reach the package by another name:\n%s", src)
	}
}
