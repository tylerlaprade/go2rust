package main

import (
	"go/ast"
	"go/types"
)

// renameLocalConstantsBoundAgain renames each constant a function, or a
// function literal of a package-level declaration, declares whose name a
// variable of the same function also has: a parameter, a result, a local,
// a range variable or a type switch variable. A Go
// constant is in scope from its declaration to the end of its block, but
// the Rust const item it becomes is in scope across the whole block and the
// blocks inside it, where a pattern can't bind its name (E0530, #494). The
// constant's identifiers take the name with _const appended, or with more
// underscores when the package has an identifier spelled so already, in Go
// or as a function's Rust name.
// go/types keys its information by the identifier, so it stays with them.
func renameLocalConstantsBoundAgain(info *types.Info, files []*ast.File) {
	if info == nil {
		return
	}
	// A name is taken in its Go spelling and in the Rust one a function
	// takes: a function nConst is n_const in Rust.
	taken := make(map[string]bool)
	for ident := range info.Defs {
		taken[ident.Name] = true
		taken[RustFunctionName(ident.Name)] = true
	}
	for ident := range info.Uses {
		taken[ident.Name] = true
		taken[RustFunctionName(ident.Name)] = true
	}
	renamed := make(map[types.Object]string)
	// Each function, and each function literal of a package-level
	// declaration, as var f = func() { ... }(), is one Rust function body.
	var bodies []ast.Node
	for _, file := range files {
		for _, decl := range file.Decls {
			switch decl := decl.(type) {
			case *ast.FuncDecl:
				if decl.Body != nil {
					bodies = append(bodies, decl)
				}
			case *ast.GenDecl:
				ast.Inspect(decl, func(n ast.Node) bool {
					if lit, ok := n.(*ast.FuncLit); ok {
						bodies = append(bodies, lit)
						return false
					}
					return true
				})
			}
		}
	}
	for _, body := range bodies {
		varNames := make(map[string]bool)
		var constants []*types.Const
		ast.Inspect(body, func(n ast.Node) bool {
			switch node := n.(type) {
			case *ast.Ident:
				switch obj := info.Defs[node].(type) {
				case *types.Var:
					if !obj.IsField() && obj.Name() != "_" {
						varNames[obj.Name()] = true
					}
				case *types.Const:
					if obj.Pkg() != nil && obj.Parent() != nil && obj.Parent() != obj.Pkg().Scope() {
						constants = append(constants, obj)
					}
				}
			case *ast.CaseClause:
				if obj := info.Implicits[node]; obj != nil {
					varNames[obj.Name()] = true
				}
			}
			return true
		})
		for _, constant := range constants {
			if !varNames[constant.Name()] {
				continue
			}
			name := constant.Name() + "_const"
			for taken[name] {
				name += "_"
			}
			taken[name] = true
			renamed[constant] = name
		}
	}
	if len(renamed) == 0 {
		return
	}
	for ident, obj := range info.Defs {
		if name, ok := renamed[obj]; ok {
			ident.Name = name
		}
	}
	for ident, obj := range info.Uses {
		if name, ok := renamed[obj]; ok {
			ident.Name = name
		}
	}
}
