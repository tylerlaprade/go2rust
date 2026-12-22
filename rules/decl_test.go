package rules

import (
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"strings"
	"testing"

	"go2rust/facts"
)

func TestTypeSupportPlacement(t *testing.T) {
	const src = `package p
type (
	Line struct{ Quantity int }
	Count int
	Valuer interface{ Value() int }
)
func (l Line) Value() int { return l.Quantity }
func Work() { type Local struct{ N int } }
func Last() {}
`
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "p.go", src, 0)
	if err != nil {
		t.Fatal(err)
	}
	files := []*ast.File{file}
	info := &types.Info{
		Types:      map[ast.Expr]types.TypeAndValue{},
		Defs:       map[*ast.Ident]types.Object{},
		Uses:       map[*ast.Ident]types.Object{},
		Selections: map[*ast.SelectorExpr]*types.Selection{},
		Scopes:     map[ast.Node]*types.Scope{},
	}
	pkg, err := new(types.Config).Check("p", fset, files, info)
	if err != nil {
		t.Fatal(err)
	}
	rust := New(facts.Compute(info, files), pkg).File(file)
	rest := rust
	for _, item := range []string{
		"pub struct Line", "pub struct Count", "pub struct Valuer", "impl Valuer",
		"impl Line", "pub fn Work", "pub struct Local", "go_struct!(Local", "impl GoType for Local",
		"pub fn Last", "go_struct!(Line", "impl GoType for Line", "fn __Line_Value",
		"go_newtype!(Count", "impl GoType for Count", "go_interface!(Valuer", "impl GoType for Valuer",
	} {
		var found bool
		_, rest, found = strings.Cut(rest, item)
		if !found {
			t.Fatalf("missing or misplaced %q in:\n%s", item, rust)
		}
	}
}
