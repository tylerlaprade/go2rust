package plain

import (
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"
)

func checked(t *testing.T, source string) *packages.Package {
	t.Helper()
	fs := token.NewFileSet()
	file, err := parser.ParseFile(fs, "example.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	info := &types.Info{
		Types: map[ast.Expr]types.TypeAndValue{}, Defs: map[*ast.Ident]types.Object{}, Uses: map[*ast.Ident]types.Object{},
		Selections: map[*ast.SelectorExpr]*types.Selection{}, Implicits: map[ast.Node]types.Object{}, Scopes: map[ast.Node]*types.Scope{}, FileVersions: map[*ast.File]string{},
	}
	conf := types.Config{Importer: importer.Default(), Sizes: types.SizesFor("gc", "amd64")}
	syntax := []*ast.File{file}
	pkg, err := conf.Check(file.Name.Name, fs, syntax, info)
	if err != nil {
		t.Fatal(err)
	}
	return &packages.Package{Name: pkg.Name(), Types: pkg, TypesInfo: info, TypesSizes: conf.Sizes, Syntax: syntax, Fset: fs}
}

func TestReportsEveryPlaceInSourceOrder(t *testing.T) {
	p := checked(t, `package main
import "net"
func f() { f() }
func main() {
 net.ParseIP(""); net.ParseIP("bad")
 if true {
  f()
  f()
 }
 go f()
}`)
	reasons := Check(p)
	all := inspect(p).whys
	for i, r := range all {
		if i > 0 && r.Position.Offset < all[i-1].Position.Offset {
			t.Fatalf("out of order: %v", reasons)
		}
	}
	for _, want := range []string{"example.go:2: it imports net", "example.go:3: f can call itself", "example.go:10: it starts a goroutine"} {
		if !strings.Contains(strings.Join(reasons, "\n"), want) {
			t.Errorf("missing %q in %q", want, reasons)
		}
	}
	if strings.Count(strings.Join(reasons, "\n"), "it uses net.ParseIP") != 2 {
		t.Errorf("lost a call in %q", reasons)
	}
}
