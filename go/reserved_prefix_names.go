package main

import (
	"go/ast"
	"go/types"
	"strings"
)

// reservedNamePrefix starts the names of the temporaries the translation
// binds around translated Go expressions: __recv, __result, __guard.
const reservedNamePrefix = "__"

// renameReservedPrefixBindings renames each local variable, parameter,
// result and local constant whose name starts with reservedNamePrefix, so
// that no temporary bound in a block that reads it shadows it: a Go
// variable __recv passed to a method call read the call's receiver (#557).
// It runs once, on the program's own syntax, before the loader's rewrites:
// the names they add, as __slot_v and __cell_p, take the prefix too and
// keep it.
// Its identifiers take the name with a u in front, or with underscores
// after it as well when the package has an identifier spelled so already.
// A package-level name is a Rust item, which a temporary doesn't shadow,
// and a field or a method is reached through a selector; both keep their
// names. go/types keys its information by the identifier, so it stays
// with them.
func renameReservedPrefixBindings(info *types.Info, files []*ast.File) {
	if info == nil {
		return
	}
	taken := make(map[string]bool)
	for ident := range info.Defs {
		taken[ident.Name] = true
	}
	for ident := range info.Uses {
		taken[ident.Name] = true
	}
	// Bindings that share a name share its new name, so they shadow one
	// another as they did; the name depends only on the program's own
	// names, not on the order the bindings are met in.
	renamed := make(map[string]string)
	nameFor := func(obj types.Object) (string, bool) {
		if obj == nil || !strings.HasPrefix(obj.Name(), reservedNamePrefix) || obj.Pkg() == nil || obj.Parent() == nil || obj.Parent() == obj.Pkg().Scope() {
			return "", false
		}
		switch o := obj.(type) {
		case *types.Var:
			if o.IsField() {
				return "", false
			}
		case *types.Const:
		default:
			return "", false
		}
		if name, ok := renamed[obj.Name()]; ok {
			return name, true
		}
		name := "u" + obj.Name()
		for taken[name] {
			name += "_"
		}
		renamed[obj.Name()] = name
		return name, true
	}
	rename := func(ident *ast.Ident, obj types.Object) {
		// An identifier another pass has renamed already keeps its name.
		if ident == nil || obj == nil || ident.Name != obj.Name() {
			return
		}
		if name, ok := nameFor(obj); ok {
			ident.Name = name
		}
	}
	for ident, obj := range info.Defs {
		rename(ident, obj)
	}
	for ident, obj := range info.Uses {
		rename(ident, obj)
	}
	// switch __v := x.(type) declares a variable in each case, which
	// Implicits records; the header's identifier has no object of its own.
	for _, file := range files {
		ast.Inspect(file, func(n ast.Node) bool {
			ts, ok := n.(*ast.TypeSwitchStmt)
			if !ok {
				return true
			}
			assign, ok := ts.Assign.(*ast.AssignStmt)
			if !ok || len(assign.Lhs) != 1 {
				return true
			}
			ident, ok := assign.Lhs[0].(*ast.Ident)
			if !ok || !strings.HasPrefix(ident.Name, reservedNamePrefix) {
				return true
			}
			for _, stmt := range ts.Body.List {
				clause, ok := stmt.(*ast.CaseClause)
				if !ok {
					continue
				}
				if obj := info.Implicits[clause]; obj != nil && obj.Name() == ident.Name {
					if name, ok := nameFor(obj); ok {
						ident.Name = name
						break
					}
				}
			}
			return true
		})
	}
}
