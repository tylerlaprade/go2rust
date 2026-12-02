package main

import (
	"go/ast"
	"go/types"
)

// shadowedNilName is the name a variable, constant or function a program
// calls nil goes by. Many places decide that an operand is the predeclared
// nil from its name, so a binding named nil would read as nil, and Rust has
// no binding named None either (#457).
const shadowedNilName = "__go_shadowed_nil"

// renamedNilBindings maps each binding named nil that
// renameShadowingNilBindings renamed, and each local whose name starts with
// __ that renameReservedPrefixBindings renamed, to the name its identifiers
// took.
var renamedNilBindings = map[types.Object]string{}

// bindingName is the name obj's identifiers have in the syntax being
// translated: its own, or the one a binding named nil was renamed to. A
// package-level variable's initializer is found by it (#488).
func bindingName(obj types.Object) string {
	if name, ok := renamedNilBindings[obj]; ok {
		return name
	}
	return obj.Name()
}

// renameShadowingNilBindings renames every identifier that denotes a
// variable, constant or function named nil, which shadows the predeclared
// nil, to shadowedNilName, or to that name with trailing underscores when
// the package has an identifier spelled so already. go/types keys its information by the identifier,
// not its name, so the information stays with it. A field or a method named
// nil is reached through a selector, where nil can't be meant, and keeps its
// name.
func renameShadowingNilBindings(info *types.Info, files []*ast.File) {
	if info == nil {
		return
	}
	universeNil := types.Universe.Lookup("nil")
	// The name must be one no identifier of the package has already.
	taken := make(map[string]bool)
	for ident := range info.Defs {
		taken[ident.Name] = true
	}
	for ident := range info.Uses {
		taken[ident.Name] = true
	}
	name := shadowedNilName
	for taken[name] {
		name += "_"
	}
	rename := func(ident *ast.Ident, obj types.Object) {
		if ident == nil || ident.Name != "nil" || obj == nil || obj == universeNil {
			return
		}
		switch o := obj.(type) {
		case *types.Var:
			if o.IsField() {
				return
			}
		case *types.Const:
		case *types.Func:
			if sig, ok := o.Type().(*types.Signature); ok && sig.Recv() != nil {
				return
			}
		default:
			return
		}
		ident.Name = name
		renamedNilBindings[obj] = name
	}
	for ident, obj := range info.Defs {
		rename(ident, obj)
	}
	for ident, obj := range info.Uses {
		rename(ident, obj)
	}
	// switch nil := x.(type) declares a variable in each case, which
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
			if !ok || ident.Name != "nil" {
				return true
			}
			for _, stmt := range ts.Body.List {
				if clause, ok := stmt.(*ast.CaseClause); ok {
					if obj := info.Implicits[clause]; obj != nil && obj.Name() == "nil" {
						ident.Name = name
						break
					}
				}
			}
			return true
		})
	}
}
