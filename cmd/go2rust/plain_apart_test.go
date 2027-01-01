package main

import (
	"bytes"
	"go/ast"
	"go/importer"
	"go/parser"
	"go/printer"
	"go/token"
	"go/types"
	"strings"
	"sync"
	"testing"
	"unicode"
	"unicode/utf8"
)

const shelfPackage = "shared"

var typesFromSource = sync.OnceValue(func() types.Importer {
	return importer.ForCompiler(token.NewFileSet(), "source", nil)
})

func exported(name string) string {
	first, size := utf8.DecodeRuneInString(name)
	return string(unicode.ToUpper(first)) + name[size:]
}

func twoPackages(path, source string) (main, shared string, ok bool) {
	places := token.NewFileSet()
	file, err := parser.ParseFile(places, "main.go", source, parser.SkipObjectResolution)
	if err != nil {
		return "", "", false
	}
	info := &types.Info{Defs: map[*ast.Ident]types.Object{}, Uses: map[*ast.Ident]types.Object{}}
	pkg, err := (&types.Config{Importer: typesFromSource()}).Check("main", places, []*ast.File{file}, info)
	if err != nil || pkg.Scope().Len() < 2 {
		return "", "", false
	}
	outside := map[*ast.Ident]bool{}
	var start *ast.FuncDecl
	for id, obj := range info.Defs {
		if ours(pkg, obj) && id.Name != "main" && id.Name != "_" {
			id.Name = exported(id.Name)
		}
	}
	for id, obj := range info.Uses {
		if ours(pkg, obj) {
			id.Name = exported(id.Name)
			outside[id] = obj.Parent() == pkg.Scope()
		}
	}
	var others []ast.Decl
	for _, d := range file.Decls {
		if fn, isFunc := d.(*ast.FuncDecl); isFunc && fn.Recv == nil && fn.Name.Name == "main" {
			start = fn
		} else if g, isGeneral := d.(*ast.GenDecl); !isGeneral || g.Tok != token.IMPORT {
			others = append(others, d)
		}
	}
	text := func(d ast.Decl) string {
		var out bytes.Buffer
		if err := printer.Fprint(&out, places, d); err != nil {
			panic(err)
		}
		return out.String()
	}
	var parts []string
	for _, d := range others {
		parts = append(parts, text(d))
	}
	again := strings.Replace(text(start), "func main()", "func Again()", 1)
	for n := range ast.Preorder(start.Body) {
		if id, isName := n.(*ast.Ident); isName && outside[id] {
			id.Name = shelfPackage + "." + id.Name
		}
	}
	start.Body.List = append(start.Body.List, &ast.ExprStmt{X: &ast.CallExpr{Fun: ast.NewIdent(shelfPackage + ".Again")}})
	shared = strings.Replace(written(strings.Join(append(parts, again), "\n\n"), nil), "package main", "package "+shelfPackage, 1)
	main = strings.Replace(written(text(start), nil), "import (\n", "import (\n\t\""+path+"/"+shelfPackage+"\"\n", 1)
	return main, shared, true
}

func ours(pkg *types.Package, obj types.Object) bool {
	if obj == nil || obj.Pkg() != pkg {
		return false
	}
	switch v := obj.(type) {
	case *types.Var:
		return v.IsField() || v.Parent() == pkg.Scope()
	case *types.Func:
		return true
	case *types.TypeName, *types.Const:
		return obj.Parent() == pkg.Scope()
	}
	return false
}

func TestAProgramIsSplitIntoTwoPackages(t *testing.T) {
	source := written("func main() {\n\tb := badge{\"a\", 1}\n\tfmt.Println(b.bump(), look(&b), b.name)\n}", recordParts)
	main, shared, ok := twoPackages("held/case_0", source)
	if !ok {
		t.Fatal("it isn't split")
	}
	for _, want := range []string{"\"held/case_0/shared\"", "b := shared.Badge{\"a\", 1}", "fmt.Println(b.Bump(), shared.Look(&b), b.Name)", "shared.Again()"} {
		if !strings.Contains(main, want) {
			t.Errorf("want %q in\n%s", want, main)
		}
	}
	for _, want := range []string{"package shared", "type Badge struct", "func Again()", "b := Badge{\"a\", 1}", "func (b *Badge) Bump() int", "func Look(b *Badge) int"} {
		if !strings.Contains(shared, want) {
			t.Errorf("want %q in\n%s", want, shared)
		}
	}
}
