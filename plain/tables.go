package plain

import (
	"go/ast"
	"go/types"
	"slices"
)

const tableBytes = 256 << 10

func (j *judge) planTables() {
	j.tables = map[ast.Node]bool{}
	uses := map[types.Object][]*ast.Ident{}
	for id, obj := range j.TypesInfo.Uses {
		uses[obj] = append(uses[obj], id)
	}
	left := tableBytes / int64(len(j.local)+1)
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			id, ok := n.(*ast.Ident)
			if !ok {
				continue
			}
			v, _ := j.TypesInfo.Defs[id].(*types.Var)
			if v == nil || v.Parent() == nil || v.Parent() == j.Types.Scope() {
				continue
			}
			list, ok := types.Unalias(v.Type()).(*types.Array)
			if !ok || !is(list.Elem(), types.IsNumeric|types.IsBoolean) || slices.ContainsFunc(uses[v], j.wholeArray) {
				continue
			}
			made, ok := j.madeEmpty(id)
			if size := j.TypesSizes.Sizeof(list); ok && size <= left {
				left -= size
				j.tables[id] = true
				j.tables[made] = true
				if literal, ok := made.(*ast.CompositeLit); ok {
					j.tables[literal.Type] = true
				}
				for _, use := range uses[v] {
					j.tables[use] = true
				}
			}
		}
	}
}

func (j *judge) madeEmpty(id *ast.Ident) (ast.Expr, bool) {
	var names, values []ast.Expr
	switch p := j.parents[id].(type) {
	case *ast.ValueSpec:
		if len(p.Values) == 0 {
			return p.Type, true
		}
		names, values = identsOf(p.Names), p.Values
	case *ast.AssignStmt:
		names, values = p.Lhs, p.Rhs
	default:
		return nil, false
	}
	at := slices.Index(names, ast.Expr(id))
	if at < 0 || len(names) != len(values) {
		return nil, false
	}
	literal, ok := values[at].(*ast.CompositeLit)
	return literal, ok && len(literal.Elts) == 0
}

func (j *judge) wholeArray(id *ast.Ident) bool {
	switch p := j.parents[id].(type) {
	case *ast.IndexExpr:
		return p.X != id
	case *ast.SliceExpr:
		return !j.fillsFromInput(p)
	case *ast.CallExpr:
		return j.builtin(p) != "len"
	case *ast.RangeStmt:
		return p.X != id || p.Value != nil
	}
	return true
}
