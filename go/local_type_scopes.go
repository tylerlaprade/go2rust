package main

import (
	"go/ast"
	"go/token"
	"go/types"
)

// scopeLocalTypeDeclarations moves a type declared in a function, and the
// statements after it in its block, into a block of their own where Rust
// needs one to scope the type as Go does (#507, #505).
//
// A Go type is in scope from its declaration to the end of its block. The
// Rust item or `use` it becomes is in scope across the whole block, so a
// statement before the declaration that names another object of the type's
// name, a package function or type, would name the local type instead:
//
//	measure(1)        // the package function
//	type measure int  // from here on, the local type
//
// The statements from the declaration on are written as a nested block
// then. A function's defined basic type that is declared in a module of its
// own gets one in a case or select clause too, whose end gives its name
// back to the outer type of that name.
func scopeLocalTypeDeclarations(info *types.Info, files []*ast.File) {
	if info == nil {
		return
	}
	for _, file := range files {
		ast.Inspect(file, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.BlockStmt:
				n.List = scopeLocalTypeDeclsInList(info, n.List, false)
			case *ast.CaseClause:
				n.Body = scopeLocalTypeDeclsInList(info, n.Body, true)
			case *ast.CommClause:
				n.Body = scopeLocalTypeDeclsInList(info, n.Body, true)
			}
			return true
		})
	}
}

func scopeLocalTypeDeclsInList(info *types.Info, list []ast.Stmt, clause bool) []ast.Stmt {
	for i, stmt := range list {
		declStmt, ok := stmt.(*ast.DeclStmt)
		if !ok {
			continue
		}
		genDecl, ok := declStmt.Decl.(*ast.GenDecl)
		if !ok || genDecl.Tok != token.TYPE {
			continue
		}
		needsBlock := false
		for _, spec := range genDecl.Specs {
			typeSpec, ok := spec.(*ast.TypeSpec)
			if !ok || typeSpec.Name == nil {
				continue
			}
			obj := info.Defs[typeSpec.Name]
			if obj == nil {
				continue
			}
			if statementsNameAnotherObject(info, list[:i], typeSpec.Name.Name, obj) {
				needsBlock = true
			}
			if clause && localScalarTypeHasModule(info, obj) {
				needsBlock = true
			}
		}
		if !needsBlock || (i == 0 && !clause) || statementsHaveLabel(list[i:]) {
			continue
		}
		block := &ast.BlockStmt{
			Lbrace: stmt.Pos(),
			List:   append([]ast.Stmt(nil), list[i:]...),
			Rbrace: list[len(list)-1].End(),
		}
		return append(list[:i:i], block)
	}
	return list
}

// statementsNameAnotherObject reports whether stmts name an object called
// name other than obj.
func statementsNameAnotherObject(info *types.Info, stmts []ast.Stmt, name string, obj types.Object) bool {
	found := false
	for _, stmt := range stmts {
		ast.Inspect(stmt, func(n ast.Node) bool {
			if found {
				return false
			}
			ident, ok := n.(*ast.Ident)
			if !ok || ident.Name != name {
				return true
			}
			if used := info.Uses[ident]; used != nil && used != obj {
				found = true
			}
			return true
		})
		if found {
			return true
		}
	}
	return false
}

// localScalarTypeHasModule reports whether obj is a function's defined
// basic type that another type, function, variable or constant of its
// package names too, which is declared in a module of its own.
func localScalarTypeHasModule(info *types.Info, obj types.Object) bool {
	if !isLocalScalarNewtype(obj) {
		return false
	}
	typeName := obj.(*types.TypeName)
	return !localTypeNameIsUnique(typeName, info, typeName.Pkg())
}

// statementsHaveLabel reports whether one of stmts is labeled, which a goto
// before them could jump to: Go has no goto into a block.
func statementsHaveLabel(stmts []ast.Stmt) bool {
	for _, stmt := range stmts {
		if _, ok := stmt.(*ast.LabeledStmt); ok {
			return true
		}
	}
	return false
}
