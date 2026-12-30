package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"

	"go2rust/rules"
)

func (e *writer) planSets() {
	for _, file := range e.Syntax {
		for node := range ast.Preorder(file) {
			switch n := node.(type) {
			case *ast.AssignStmt:
				if n.Tok == token.DEFINE {
					e.planSet(n.Lhs, n.Rhs)
				}
			case *ast.ValueSpec:
				e.planSet(identsOf(n.Names), n.Values)
			}
		}
	}
}

func (e *writer) planSet(left, right []ast.Expr) {
	if len(left) != 1 || len(right) != 1 {
		return
	}
	v := e.object(left[0])
	if v == nil {
		return
	}
	table, ok := types.Unalias(v.Type()).(*types.Map)
	if !ok || !types.Identical(table.Elem(), types.Typ[types.Bool]) {
		return
	}
	switch x := right[0].(type) {
	case *ast.CompositeLit:
		if len(x.Elts) > 0 {
			return
		}
	case *ast.CallExpr:
		if e.builtin(x) != "make" || len(x.Args) != 1 {
			return
		}
	default:
		return
	}
	seen := false
	for id, obj := range e.TypesInfo.Uses {
		if obj != v {
			continue
		}
		idx, ok := e.parents[id].(*ast.IndexExpr)
		if !ok || idx.X != id {
			return
		}
		set, ok := e.parents[idx].(*ast.AssignStmt)
		if !ok || len(set.Rhs) != 1 {
			return
		}
		switch {
		case len(set.Lhs) == 2 && set.Tok == token.DEFINE && set.Rhs[0] == idx && set.Lhs[0].(*ast.Ident).Name == "_":
			seen = true
		case len(set.Lhs) == 1 && set.Tok == token.ASSIGN && set.Lhs[0] == idx:
			k := e.TypesInfo.Types[set.Rhs[0]].Value
			if k == nil || !constant.BoolVal(k) {
				return
			}
		default:
			return
		}
	}
	if !seen {
		return
	}
	e.sets[v] = true
}

func (e *writer) setBinding(v types.Object) string {
	key := e.rust(types.Unalias(v.Type()).(*types.Map).Key())
	if e.drawn[v] {
		return "let mut " + e.name(v) + " = HashSet::new();\n"
	}
	return "let mut " + e.name(v) + ": HashSet<" + key + "> = HashSet::new();\n"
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
