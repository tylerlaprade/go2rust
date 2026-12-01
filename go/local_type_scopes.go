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
//
// The pass runs as a file is written, after every rewrite that type-checks
// the package again: checked again, x, y := 2, 3 moved into a block would
// declare a new x rather than assign the one before the block.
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
		if !needsBlock || (i == 0 && !clause) || gotoTargetsLabelIn(list[:i], list[i:]) {
			continue
		}
		// A case's closing fallthrough stays in the case, where the
		// switch looks for it.
		moved, rest := list[i:], []ast.Stmt(nil)
		if last, ok := moved[len(moved)-1].(*ast.BranchStmt); ok && last.Tok == token.FALLTHROUGH {
			moved, rest = moved[:len(moved)-1], moved[len(moved)-1:]
		}
		if len(moved) == 0 {
			continue
		}
		block := &ast.BlockStmt{
			Lbrace: stmt.Pos(),
			List:   append([]ast.Stmt(nil), moved...),
			Rbrace: moved[len(moved)-1].End(),
		}
		return append(append(list[:i:i], block), rest...)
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
			if sel, ok := n.(*ast.SelectorExpr); ok {
				// fmt.Println and x.measure are reached through their
				// package or value, which no local type shadows.
				ast.Inspect(sel.X, func(n ast.Node) bool {
					if ident, ok := n.(*ast.Ident); ok && ident.Name == name {
						if used := info.Uses[ident]; used != nil && used != obj {
							found = true
						}
					}
					return !found
				})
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

// localScalarTypeHasModule reports whether obj is a function's type that
// is declared at the top level (isLocalHoistedNewtype) and that another
// type, function, variable or constant of its package names too, which is
// declared in a module of its own.
func localScalarTypeHasModule(info *types.Info, obj types.Object) bool {
	if !isLocalHoistedNewtype(obj) {
		return false
	}
	typeName := obj.(*types.TypeName)
	return !localTypeNameIsUnique(typeName, info, typeName.Pkg())
}

// gotoTargetsLabelIn reports whether a goto in before jumps to a statement
// of after that is labeled: Go has no goto into a block, so after can't be
// moved into one then. A label that only break or continue name, or that
// only gotos inside after jump to, is no reason to keep after as it is.
func gotoTargetsLabelIn(before, after []ast.Stmt) bool {
	labels := map[string]bool{}
	for _, stmt := range after {
		for labeled, ok := stmt.(*ast.LabeledStmt); ok; labeled, ok = labeled.Stmt.(*ast.LabeledStmt) {
			labels[labeled.Label.Name] = true
		}
	}
	if len(labels) == 0 {
		return false
	}
	found := false
	for _, stmt := range before {
		ast.Inspect(stmt, func(n ast.Node) bool {
			if branch, ok := n.(*ast.BranchStmt); ok && branch.Tok == token.GOTO && branch.Label != nil && labels[branch.Label.Name] {
				found = true
			}
			return !found
		})
	}
	return found
}
