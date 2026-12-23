package main

import (
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"os"
	"path/filepath"
	"slices"
	"testing"
)

func TestHidingLocals(t *testing.T) {
	dir := t.TempDir()
	program := `package main
import alias "fmt"
const v = 3
type box struct{ width int }
func (b *box) copy(v box) {
	b.width = v.width
	var width int
	for i, n := range []int{width} {
		call := func(x int) { alias.Println(i, n, x) }
		call(n)
	}
}`
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(program), 0o600); err != nil {
		t.Fatal(err)
	}
	names, err := localNames(dir)
	if err != nil {
		t.Fatal(err)
	}
	if want := []string{"b", "call", "i", "n", "width", "x"}; !slices.Equal(names, want) {
		t.Fatalf("got %q, want %q", names, want)
	}
}

func TestEveryDeclarationProducesLegalGo(t *testing.T) {
	for kind, declare := range declarations {
		t.Run(kind, func(t *testing.T) {
			fset := token.NewFileSet()
			source := `package main
type Pair[A, B any] struct{ First A; Second B }
type Pointer *int
type Alias = int
type Interface interface{ Call() }
func main() {}`
			file, err := parser.ParseFile(fset, "main.go", source, 0)
			if err != nil {
				t.Fatal(err)
			}
			got := receivers(file)
			if !slices.Equal(got, []receiver{{"Pair", 2}}) {
				t.Fatalf("receivers: %v", got)
			}
			extra := declare([]string{"go_div", "go_rem", "String", "Option", "v_"}, got)
			added, err := parser.ParseFile(fset, "extra.go", "package main\n"+extra, 0)
			if err != nil {
				t.Fatal(err)
			}
			if _, err := new(types.Config).Check("example.com/main", fset, []*ast.File{file, added}, nil); err != nil {
				t.Fatal(err)
			}
		})
	}
}
