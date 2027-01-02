package plain

import (
	"go/ast"
	"go/types"
	"slices"
)

func (e *writer) returnedValues(r *ast.ReturnStmt) []string {
	var values []string
	for i, x := range r.Results {
		values = append(values, e.returned(r, x, r.Results[i+1:]))
	}
	return values
}

func (e *writer) returned(r *ast.ReturnStmt, x ast.Expr, later []ast.Expr) string {
	if e.ownText(x) && len(later) == 0 || e.leavesWith(r, x, later) {
		return e.wrapped(x, e.expr(x).code)
	}
	return e.value(x).code
}

func (e *writer) leavesWith(r *ast.ReturnStmt, x ast.Expr, later []ast.Expr) bool {
	v, fn := e.ownLocal(x)
	if v == nil || slices.ContainsFunc(later, func(next ast.Expr) bool { return !e.standsAlone(next, v) }) {
		return false
	}
	for n := ast.Node(r); n != fn; n = e.parents[n] {
		if e.headerNames(n, v) {
			return false
		}
	}
	return true
}

func (e *writer) ownLocal(x ast.Expr) (*types.Var, ast.Node) {
	v, ok := e.object(x).(*types.Var)
	if !ok || v.Parent() == e.Package.Types.Scope() || failure(v.Type()) || e.singleError(v.Type()) || e.view(x) || e.shared(v) {
		return nil, nil
	}
	if held := e.holding(x).form; held != itself && held != counted {
		return nil, nil
	}
	fn := e.enclosing(x)
	if fn == nil || v.Pos() < fn.Pos() || fn.End() <= v.Pos() {
		return nil, nil
	}
	return v, fn
}

func (e *writer) standsAlone(x ast.Expr, apart *types.Var) bool {
	tv := e.TypesInfo.Types[x]
	if tv.Value != nil || tv.IsNil() {
		return true
	}
	v, ok := e.object(x).(*types.Var)
	return ok && v != apart && (is(v.Type(), types.IsNumeric|types.IsBoolean) || failure(v.Type()) || is(v.Type(), types.IsString) && e.holding(x).form == itself)
}

func (e *writer) headerNames(n ast.Node, v *types.Var) bool {
	switch n := n.(type) {
	case *ast.RangeStmt:
		return e.inPlace(n.X, v) > 0
	case *ast.SwitchStmt:
		return n.Tag != nil && e.inPlace(n.Tag, v) > 0
	}
	return false
}

func (e *writer) lastUse(x ast.Expr) bool {
	v, fn := e.ownLocal(x)
	if v == nil || v.Kind() == types.ResultVar {
		return false
	}
	var statement ast.Stmt
	for n := e.parents[x]; n != fn; n = e.parents[n] {
		if s, ok := n.(ast.Stmt); ok && statement == nil {
			statement = s
		}
		if e.headerNames(n, v) || repeats(n, v) {
			return false
		}
	}
	after, last := false, true
	ast.PreorderStack(fn, nil, func(n ast.Node, around []ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncLit:
			last = last && (n == fn || e.usesIn(n, v) == 0)
		case *ast.DeferStmt, *ast.GoStmt:
			last = last && e.usesIn(n, v) == 0
		case *ast.Ident:
			if n == ast.Unparen(x) {
				after = true
				return false
			}
			if after || slices.Contains(around, ast.Node(statement)) {
				other, _ := e.TypesInfo.Uses[n].(*types.Var)
				last = last && other != v && !e.borrowsFromLocal(n, other)
			}
		}
		return last
	})
	return last && after
}

func repeats(n ast.Node, v *types.Var) bool {
	var body *ast.BlockStmt
	switch n := n.(type) {
	case *ast.ForStmt:
		body = n.Body
	case *ast.RangeStmt:
		body = n.Body
	}
	return body != nil && (v.Pos() < body.Pos() || body.End() <= v.Pos())
}

func (e *writer) borrowsFromLocal(id *ast.Ident, v *types.Var) bool {
	if v == nil || v.IsField() || v.Kind() != types.LocalVar || v.Parent() == e.Package.Types.Scope() {
		return false
	}
	return e.byteText[v] && !e.ownedBytes[v] || e.view(id) || e.refers(id) || e.borrowing[v] || e.borrows[v] == byRef
}
