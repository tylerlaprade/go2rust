package plain

import (
	"go/ast"
	"go/token"
	"go/types"

	"golang.org/x/tools/go/packages"
)

func dividesOrIndexes(p *packages.Package) bool {
	varies := func(x ast.Expr) bool { return p.TypesInfo.Types[x].Value == nil }
	for _, file := range p.Syntax {
		for n := range ast.Preorder(file) {
			switch n := n.(type) {
			case *ast.IndexExpr:
				if _, array := p.TypesInfo.TypeOf(n.X).Underlying().(*types.Array); array && varies(n.Index) {
					return true
				}
			case *ast.BinaryExpr:
				if (n.Op == token.QUO || n.Op == token.REM) && is(p.TypesInfo.TypeOf(n.Y), types.IsInteger) && varies(n.Y) {
					return true
				}
			case *ast.AssignStmt:
				if (n.Tok == token.QUO_ASSIGN || n.Tok == token.REM_ASSIGN) && is(p.TypesInfo.TypeOf(n.Rhs[0]), types.IsInteger) && varies(n.Rhs[0]) {
					return true
				}
			}
		}
	}
	return false
}
