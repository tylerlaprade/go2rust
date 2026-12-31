package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

func (e *writer) sum(x *ast.BinaryExpr) string {
	var terms []ast.Expr
	var left ast.Expr = x
	for {
		add, ok := ast.Unparen(left).(*ast.BinaryExpr)
		if !ok || add.Op != token.ADD || e.TypesInfo.Types[left].Value != nil {
			break
		}
		terms = append(terms, add.Y)
		left = add.X
	}
	var result strings.Builder
	result.WriteByte('(')
	if e.mayMove(left, x) {
		result.WriteString(e.expr(left))
	} else {
		result.WriteString(e.value(left))
	}
	for _, term := range slices.Backward(terms) {
		result.WriteString(" + ")
		result.WriteString(e.ref(term))
	}
	result.WriteByte(')')
	return result.String()
}

func (e *writer) mayMove(left ast.Expr, sum *ast.BinaryExpr) bool {
	if !left.Pos().IsValid() || e.borrowed(left) != owned || e.TypesInfo.Types[left].Value != nil || e.fn == nil {
		return false
	}
	set, ok := e.parents[sum].(*ast.AssignStmt)
	if !ok || len(set.Lhs) != 1 || (set.Tok != token.ASSIGN && set.Tok != token.DEFINE) {
		return false
	}
	var field types.Object
	base := ast.Unparen(left)
	if s, ok := base.(*ast.SelectorExpr); ok {
		sel := e.TypesInfo.Selections[s]
		if sel == nil || sel.Kind() != types.FieldVal || len(sel.Index()) != 1 {
			return false
		}
		field = sel.Obj()
		base = ast.Unparen(s.X)
	}
	v, ok := e.object(base).(*types.Var)
	if !ok || e.owners[v] || e.borrows[v] != owned || v.Parent() == e.Package.Types.Scope() {
		return false
	}
	if v == e.fn.Sig.Recv() || slices.ContainsFunc(e.fn.Results, func(r *types.Var) bool { return r == v }) {
		return false
	}
	replacing := e.object(set.Lhs[0]) == v
	if !replacing {
		for node := ast.Node(set); node != nil; node = e.parents[node] {
			switch node.(type) {
			case *ast.ForStmt, *ast.RangeStmt:
				return false
			}
		}
	}
	for n := range ast.Preorder(e.fn.Node) {
		id, ok := n.(*ast.Ident)
		if !ok || id == base || e.TypesInfo.Uses[id] != v || replacing && (id.Pos() < sum.Pos() || id.Pos() >= sum.End()) || !replacing && id.Pos() < base.Pos() {
			continue
		}
		if field != nil {
			if s, ok := e.parents[id].(*ast.SelectorExpr); ok {
				sel := e.TypesInfo.Selections[s]
				if sel != nil && sel.Kind() == types.FieldVal && len(sel.Index()) == 1 && sel.Obj() != field {
					continue
				}
			}
		}
		return false
	}
	return true
}

func (e *writer) emptyComparison(x *ast.BinaryExpr) string {
	if x.Op != token.EQL && x.Op != token.NEQ {
		return ""
	}
	other := x.X
	k := e.TypesInfo.Types[x.Y].Value
	if k == nil {
		other = x.Y
		k = e.TypesInfo.Types[x.X].Value
	}
	if k == nil || constant.StringVal(k) != "" {
		return ""
	}
	neg := ""
	if x.Op == token.NEQ {
		neg = "!"
	}
	if words, _ := e.wordsOf(other); words != "" {
		return neg + words + ".is_empty()"
	}
	return neg + e.expr(other) + ".is_empty()"
}

func (e *writer) infers(x ast.Expr) bool {
	if is(e.typ(x), types.IsString|types.IsBoolean) || e.pointer(e.typ(x)) {
		return true
	}
	switch v := ast.Unparen(x).(type) {
	case *ast.BinaryExpr:
		return e.TypesInfo.Types[x].Value == nil
	case *ast.CompositeLit:
		_, ok := e.typ(x).Underlying().(*types.Struct)
		return ok
	case *ast.CallExpr:
		return e.TypesInfo.Types[v].Value == nil && e.builtin(v) != "make"
	case *ast.Ident:
		return !e.TypesInfo.Types[v].IsNil() && e.TypesInfo.Types[v].Value == nil
	}
	return false
}

func (e *writer) fieldReadsOnly(t types.Type) bool {
	if e.fn == nil {
		return false
	}
	for n := range ast.Preorder(e.fn.Node) {
		x, ok := n.(ast.Expr)
		if !ok || e.typ(x) == nil || !types.Identical(t, e.typ(x)) {
			continue
		}
		if e.TypesInfo.Types[x].IsType() {
			if _, ok := e.parents[x].(*ast.CompositeLit); !ok {
				return false
			}
			continue
		}
		if id, ok := x.(*ast.Ident); ok && e.TypesInfo.Defs[id] != nil {
			continue
		}
		if _, ok := x.(*ast.CompositeLit); ok {
			if _, ok := e.parents[x].(*ast.AssignStmt); !ok {
				return false
			}
			continue
		}
		s, ok := e.parents[x].(*ast.SelectorExpr)
		if !ok || s.X != x || e.TypesInfo.Selections[s] == nil || e.TypesInfo.Selections[s].Kind() != types.FieldVal {
			return false
		}
	}
	return true
}
