package main

import "go/ast"

// unparenTypeDeclarations drops the parentheses around the type of each
// type declaration in files, and around the types inside it: type twin
// (pair) declares twin as type twin pair does, and type failures [](error)
// as type failures []error does. The translation reads the declared type's
// shape from its syntax (#574). go/types has recorded the type of the
// expression inside the parentheses too, so the declaration keeps its type
// information. An array's length is a constant expression, not a type, so
// its parentheses stay: [(2+1)*3]int.
func unparenTypeDeclarations(files []*ast.File) {
	for _, file := range files {
		ast.Inspect(file, func(node ast.Node) bool {
			if spec, ok := node.(*ast.TypeSpec); ok && spec.Type != nil {
				spec.Type = unparenTypeExpr(spec.Type)
			}
			return true
		})
	}
}

// unparenTypeExpr drops the parentheses around the type expr and around
// the types written inside it, and returns the type.
func unparenTypeExpr(expr ast.Expr) ast.Expr {
	expr = ast.Unparen(expr)
	switch t := expr.(type) {
	case *ast.ArrayType:
		t.Elt = unparenTypeExpr(t.Elt)
	case *ast.MapType:
		t.Key = unparenTypeExpr(t.Key)
		t.Value = unparenTypeExpr(t.Value)
	case *ast.StarExpr:
		t.X = unparenTypeExpr(t.X)
	case *ast.ChanType:
		t.Value = unparenTypeExpr(t.Value)
	case *ast.StructType:
		unparenFieldTypes(t.Fields)
	case *ast.FuncType:
		unparenFieldTypes(t.TypeParams)
		unparenFieldTypes(t.Params)
		unparenFieldTypes(t.Results)
	case *ast.InterfaceType:
		unparenFieldTypes(t.Methods)
	case *ast.IndexExpr:
		t.Index = unparenTypeExpr(t.Index)
	case *ast.IndexListExpr:
		for i, index := range t.Indices {
			t.Indices[i] = unparenTypeExpr(index)
		}
	}
	return expr
}

func unparenFieldTypes(fields *ast.FieldList) {
	if fields == nil {
		return
	}
	for _, field := range fields.List {
		if field.Type != nil {
			field.Type = unparenTypeExpr(field.Type)
		}
	}
}
