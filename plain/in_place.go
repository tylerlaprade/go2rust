package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"

	"golang.org/x/tools/go/ast/astutil"
)

func (j *judge) keepListsInPlace(known map[types.Object]bool) {
	changed := map[types.Object]bool{}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			for _, place := range j.changes(n) {
				if v := j.object(base(place)); v != nil && !known[v] && ast.Unparen(place) != base(place) && isList(v.Type()) {
					changed[v] = true
				}
			}
		}
	}
	for _, f := range j.Syntax {
		ast.Inspect(f, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.BlockStmt:
				n.List = j.withoutCopies(n.List, changed)
			case *ast.CaseClause:
				n.Body = j.withoutCopies(n.Body, changed)
			}
			return true
		})
	}
	for id, obj := range j.TypesInfo.Defs {
		if changed[obj] {
			j.no(id, "a list is changed through a copy of it")
		}
	}
}

func (j *judge) withoutCopies(list []ast.Stmt, changed map[types.Object]bool) []ast.Stmt {
	var kept []ast.Stmt
	for i, s := range list {
		define, ok := s.(*ast.AssignStmt)
		if !ok || define.Tok != token.DEFINE || len(define.Lhs) != 1 || !changed[j.object(define.Lhs[0])] || !j.standsIn(define, list[i+1:]) {
			kept = append(kept, s)
			continue
		}
		delete(changed, j.object(define.Lhs[0]))
	}
	return kept
}

func (j *judge) standsIn(define *ast.AssignStmt, rest []ast.Stmt) bool {
	v, x := j.object(define.Lhs[0]), define.Rhs[0]
	for _, s := range rest {
		if j.mayChange(s, x) {
			return false
		}
		if j.inStatement(s, v) == 0 {
			continue
		}
		if j.inStatement(s, v) > 1 {
			return false
		}
		astutil.Apply(s, func(c *astutil.Cursor) bool {
			if id, ok := c.Node().(*ast.Ident); ok && j.TypesInfo.Uses[id] == v {
				j.parents[x] = c.Parent()
				c.Replace(x)
				return false
			}
			return true
		}, nil)
		return true
	}
	return false
}

func (j *judge) inStatement(s ast.Stmt, v types.Object) (times int) {
	for n := range ast.Preorder(s) {
		if id, ok := n.(*ast.Ident); ok && j.TypesInfo.Uses[id] == v {
			times++
		}
	}
	return times
}

func (j *judge) mayChange(s ast.Stmt, x ast.Expr) bool {
	for n := range ast.Preorder(s) {
		if c, ok := n.(*ast.CallExpr); ok && j.callsTheProgram(c) {
			return true
		}
		if slices.ContainsFunc(j.changes(n), func(place ast.Expr) bool { return j.reaches(place, x) }) {
			return true
		}
	}
	return false
}

func (j *judge) reaches(place, x ast.Expr) bool {
	if v := j.object(place); v != nil {
		return j.inPlace(x, v) > 0
	}
	stored := j.TypesInfo.TypeOf(place)
	for n := range ast.Preorder(x) {
		switch n.(type) {
		case *ast.SelectorExpr, *ast.IndexExpr, *ast.StarExpr:
			if contains(stored, j.TypesInfo.TypeOf(n.(ast.Expr))) {
				return true
			}
		}
	}
	return false
}

func contains(whole, part types.Type) bool {
	if types.Identical(whole, part) {
		return true
	}
	switch t := whole.Underlying().(type) {
	case *types.Array:
		return contains(t.Elem(), part)
	case *types.Struct:
		for f := range t.Fields() {
			if contains(f.Type(), part) {
				return true
			}
		}
	}
	return false
}

func base(x ast.Expr) ast.Expr {
	for {
		switch v := ast.Unparen(x).(type) {
		case *ast.SelectorExpr:
			x = v.X
		case *ast.IndexExpr:
			x = v.X
		default:
			return v
		}
	}
}

func isList(t types.Type) bool {
	switch t.Underlying().(type) {
	case *types.Slice, *types.Map:
		return true
	}
	return false
}
