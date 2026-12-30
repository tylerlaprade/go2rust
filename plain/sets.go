package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"

	"go2rust/rules"
)

func (e *writer) setBinding(left, right []ast.Expr) string {
	if len(left) != 1 || len(right) != 1 {
		return ""
	}
	v := e.object(left[0])
	if v == nil {
		return ""
	}
	table, ok := types.Unalias(v.Type()).(*types.Map)
	if !ok || !types.Identical(table.Elem(), types.Typ[types.Bool]) {
		return ""
	}
	switch x := right[0].(type) {
	case *ast.CompositeLit:
		if len(x.Elts) > 0 {
			return ""
		}
	case *ast.CallExpr:
		if e.builtin(x) != "make" || len(x.Args) != 1 {
			return ""
		}
	default:
		return ""
	}
	seen := false
	for node := range ast.Preorder(e.fn.Node) {
		id, ok := node.(*ast.Ident)
		if !ok || e.TypesInfo.Uses[id] != v {
			continue
		}
		idx, ok := e.parents[id].(*ast.IndexExpr)
		if !ok || idx.X != id {
			return ""
		}
		set, ok := e.parents[idx].(*ast.AssignStmt)
		if !ok || len(set.Rhs) != 1 {
			return ""
		}
		switch {
		case len(set.Lhs) == 2 && set.Tok == token.DEFINE && set.Rhs[0] == idx && set.Lhs[0].(*ast.Ident).Name == "_":
			seen = true
		case len(set.Lhs) == 1 && set.Tok == token.ASSIGN && set.Lhs[0] == idx:
			k := e.TypesInfo.Types[set.Rhs[0]].Value
			if k == nil || !constant.BoolVal(k) {
				return ""
			}
		default:
			return ""
		}
	}
	if !seen {
		return ""
	}
	e.sets[v] = true
	return "let mut " + e.name(v) + ": HashSet<" + e.rust(table.Key()) + "> = HashSet::new();\n"
}

func (e *writer) insertNew(lookup *ast.IndexExpr, body *ast.BlockStmt, insert *ast.AssignStmt) string {
	call := e.expr(lookup.X) + ".insert(" + e.value(lookup.Index) + ")"
	before := rules.CommentMark(insert.Pos())
	after := rules.TrailingMark(insert.Pos(), insert.End())
	end := rules.CommentMark(body.Rbrace)
	if len(body.List) == 1 {
		return before + call + ";\n" + after + end
	}
	return before + "if " + call + " {\n" + after + e.statements(body.List[1:]) + end + "}\n"
}
