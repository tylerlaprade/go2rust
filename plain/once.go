package plain

import (
	"fmt"
	"go/ast"
	"go/types"
)

func (j *judge) calledAtOnce(x ast.Expr) bool {
	lit, ok := x.(*ast.FuncLit)
	if !ok || lit.Type.Params.NumFields()+lit.Type.Results.NumFields() > 0 {
		return false
	}
	c, ok := j.parents[lit].(*ast.CallExpr)
	if !ok || c.Fun != x {
		return false
	}
	_, ok = j.parents[c].(*ast.ExprStmt)
	return ok
}

func (j *judge) functionBody(b *ast.BlockStmt) bool {
	switch f := j.parents[b].(type) {
	case *ast.FuncDecl:
		return true
	case *ast.FuncLit:
		return j.calledAtOnce(f) || j.startedHere(f)
	}
	return false
}

func (j *judge) enclosing(n ast.Node) ast.Node {
	for {
		switch n.(type) {
		case *ast.FuncDecl, *ast.FuncLit, nil:
			return n
		}
		n = j.parents[n]
	}
}

func (j *judge) captures(n ast.Node, v types.Object) bool {
	for {
		lit, ok := j.enclosing(n).(*ast.FuncLit)
		if !ok {
			return false
		}
		if !j.calledAtOnce(lit) && (v.Pos() < lit.Pos() || v.Pos() >= lit.End()) {
			return true
		}
		n = j.parents[lit]
	}
}

func (e *writer) once(lit *ast.FuncLit) string {
	label := ""
	for n := range ast.Preorder(lit.Body) {
		if r, ok := n.(*ast.ReturnStmt); ok && e.enclosing(r) == lit {
			if label == "" {
				e.next++
				label = fmt.Sprintf("'once_%d", e.next)
			}
			e.leaves[r] = label
		}
	}
	body := "{\n" + e.body(lit.Body) + "}\n"
	if label != "" {
		return label + ": " + body
	}
	return body
}
