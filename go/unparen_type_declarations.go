package main

import "go/ast"

// unparenTypeDeclarations drops the parentheses around the type of each
// type declaration in files: type twin (pair) declares twin as type twin
// pair does, and the translation reads the declared type's shape from its
// syntax (#574). go/types has recorded the type of the expression inside
// the parentheses too, so the declaration keeps its type information.
func unparenTypeDeclarations(files []*ast.File) {
	for _, file := range files {
		ast.Inspect(file, func(node ast.Node) bool {
			if spec, ok := node.(*ast.TypeSpec); ok && spec.Type != nil {
				spec.Type = ast.Unparen(spec.Type)
			}
			return true
		})
	}
}
