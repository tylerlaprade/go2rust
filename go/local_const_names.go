package main

import (
	"go/ast"
	"go/types"
)

// renameLocalConstantsBoundAgain renames each constant a function declares
// whose name a variable of the same function also has: a parameter, a
// result, a local, a range variable or a type switch variable. A Go
// constant is in scope from its declaration to the end of its block, but
// the Rust const item it becomes is in scope across the whole block and the
// blocks inside it, where a pattern can't bind its name (E0530, #494). The
// constant's identifiers take the name with _const appended, or with more
// underscores when the package has an identifier spelled so already.
// go/types keys its information by the identifier, so it stays with them.
func renameLocalConstantsBoundAgain(info *types.Info, files []*ast.File) {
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
	renamed := make(map[types.Object]string)
	for _, file := range files {
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Body == nil {
				continue
			}
			varNames := make(map[string]bool)
			var constants []*types.Const
			ast.Inspect(fn, func(n ast.Node) bool {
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
