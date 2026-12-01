package main

import (
	"go/ast"
	"go/parser"
	"go/token"
	"strings"
	"testing"
)

// A local named __recv is renamed where it's declared, so the receiver
// temporary of a method call that reads it doesn't shadow it (#557). A
// field keeps its name.
func TestLocalNamedLikeATemporaryIsRenamed(t *testing.T) {
	rust := transpileRenamingReservedPrefixes(t, `package main

type T struct{ __n int }

func (t *T) Read(other *T) int { return other.__n }

func main() {
	a := &T{1}
	__recv := &T{2}
	_ = a.Read(__recv)
}
`)
	if !strings.Contains(rust, "let mut u__recv") {
		t.Fatalf("__recv should be declared as u__recv:\n%s", rust)
	}
	if strings.Contains(rust, "let mut __recv =") {
		t.Fatalf("the variable __recv should not keep its name:\n%s", rust)
	}
	if !strings.Contains(rust, "__n") {
		t.Fatalf("the field __n should keep its name:\n%s", rust)
	}
}

// transpileRenamingReservedPrefixes is transpileTypedRegression with the
// renaming the loader does on a program's own syntax.
func transpileRenamingReservedPrefixes(t *testing.T, src string) string {
	t.Helper()
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "main.go", src, 0)
	if err != nil {
		t.Fatalf("ParseFile(main.go) error = %v", err)
	}
	typeInfo, err := NewTypeInfo([]*ast.File{file}, fset)
	if err != nil {
		t.Fatalf("NewTypeInfo() error = %v", err)
	}
	renameReservedPrefixBindings(typeInfo.info, []*ast.File{file})
	return transpileParsedRegression(t, file, fset, typeInfo)
}

// __x and __x_ beside a u__x each get a name of their own.
func TestRenamedLocalsGetDistinctNames(t *testing.T) {
	rust := transpileRenamingReservedPrefixes(t, `package main

func main() {
	__x := 1
	__x_ := 2
	u__x := 3
	println(__x, __x_, u__x)
}
`)
	for _, want := range []string{"let mut u__x_ = ", "let mut u__x__ = ", "let mut u__x = "} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
