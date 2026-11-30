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

// renameShadowingNilBindings renames every identifier that denotes a
// variable, constant or function named nil, which shadows the predeclared
// nil, to shadowedNilName. go/types keys its information by the identifier,
// not its name, so the information stays with it. A field or a method named
// nil is reached through a selector, where nil can't be meant, and keeps its
// name.
func renameShadowingNilBindings(info *types.Info) {
	if info == nil {
		return
	}
	universeNil := types.Universe.Lookup("nil")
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
		ident.Name = shadowedNilName
	}
	for ident, obj := range info.Defs {
		rename(ident, obj)
	}
	for ident, obj := range info.Uses {
		rename(ident, obj)
	}
}
