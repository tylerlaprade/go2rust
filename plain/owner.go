package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
)

func (j *judge) builtin(e ast.Expr) string {
	c, ok := e.(*ast.CallExpr)
	if !ok {
		return ""
	}
	id, ok := ast.Unparen(c.Fun).(*ast.Ident)
	if !ok {
		return ""
	}
	if _, ok := j.TypesInfo.Uses[id].(*types.Builtin); !ok {
		return ""
	}
	return id.Name
}

func (j *judge) manages(c *ast.CallExpr, name string) {
	if name == "cap" && j.view(c.Args[0]) {
		return
	}
	stands := true
	switch parent := j.parents[c].(type) {
	case *ast.AssignStmt:
		stands = name == "len" || name == "append" && j.grows(parent) || name == "make" && parent.Tok == token.DEFINE && j.makes(c)
	case *ast.ValueSpec:
		stands = name == "len" || name == "make" && j.makes(c)
	case *ast.ExprStmt:
		stands = name == "delete" && !j.loans[j.object(c.Args[0])]
	default:
		stands = name == "len"
	}
	if !stands {
		j.no(c, "no rule covers this "+name)
	}
}

func (j *judge) grows(s *ast.AssignStmt) bool {
	if s.Tok != token.ASSIGN || len(s.Lhs) != 1 || len(s.Rhs) != 1 || j.builtin(s.Rhs[0]) != "append" {
		return false
	}
	c := s.Rhs[0].(*ast.CallExpr)
	if to, ok := s.Lhs[0].(*ast.IndexExpr); ok {
		from, ok := c.Args[0].(*ast.IndexExpr)
		if !ok || j.object(to.X) == nil || j.object(to.X) != j.object(from.X) || j.isMap(to.X) || c.Ellipsis.IsValid() || len(c.Args) < 2 {
			return false
		}
		for _, arg := range c.Args[1:] {
			if j.inPlace(arg, j.object(to.X)) != 0 {
				return false
			}
		}
		if obj := j.object(to.Index); obj != nil {
			return obj == j.object(from.Index)
		}
		a, b := j.TypesInfo.Types[to.Index].Value, j.TypesInfo.Types[from.Index].Value
		return a != nil && b != nil && constant.Compare(a, token.EQL, b)
	}
	to, named := s.Lhs[0].(*ast.Ident)
	from, same := c.Args[0].(*ast.Ident)
	return named && same && j.TypesInfo.Uses[to] == j.TypesInfo.Uses[from] && len(c.Args) > 1 && !c.Ellipsis.IsValid() && unnamed(j.TypesInfo.TypeOf(to))
}

func (j *judge) renews(s *ast.AssignStmt) bool {
	if s.Tok != token.ASSIGN || len(s.Lhs) != 1 || len(s.Rhs) != 1 || !j.returnsList(s.Rhs[0]) {
		return false
	}
	v := j.object(s.Lhs[0])
	if v == nil || v.Parent() == j.Types.Scope() || j.loans[v] || j.view(s.Lhs[0]) {
		return false
	}
	for at := j.parents[s]; at != nil; at = j.parents[at] {
		if loop, ok := at.(*ast.RangeStmt); ok && j.inPlace(loop.X, v) > 0 {
			return false
		}
	}
	return true
}

func (j *judge) makes(c *ast.CallExpr) bool {
	t := j.TypesInfo.TypeOf(c)
	if !unnamed(t) || !j.many(t) {
		return false
	}
	list, ok := t.Underlying().(*types.Slice)
	if !ok {
		return len(c.Args) == 1
	}
	if j.makesView(c) {
		return true
	}
	if len(c.Args) == 3 {
		return j.between(c.Args[1], 0, 0) && j.between(c.Args[2], 0, 1000)
	}
	n := j.TypesInfo.Types[c.Args[1]]
	fits := n.Value == nil && types.Identical(n.Type, types.Typ[types.Int]) || j.between(c.Args[1], 0, 1000000)
	return fits && j.TypesSizes.Sizeof(list.Elem()) > 0
}

func (j *judge) between(e ast.Expr, least, most int64) bool {
	v := j.TypesInfo.Types[e].Value
	if v == nil {
		return false
	}
	n, exact := constant.Int64Val(constant.ToInt(v))
	return exact && least <= n && n <= most
}

func unnamed(t types.Type) bool {
	switch types.Unalias(t).(type) {
	case *types.Slice, *types.Map:
		return true
	}
	return false
}

func (j *judge) element(place ast.Expr, at *ast.IndexExpr) {
	owner, ok := at.X.(*ast.Ident)
	if !ok || !unnamed(j.TypesInfo.TypeOf(owner)) {
		j.no(place, "a list or map is changed that no variable holds")
		return
	}
	if borrowedList(j.TypesInfo.TypeOf(at)) != nil {
		set, ok := j.parents[place].(*ast.AssignStmt)
		if !ok || !j.grows(set) {
			j.no(at, "a row is replaced by a list that could be shared")
		}
	}
	if j.loans[j.TypesInfo.Uses[owner]] {
		j.no(place, "a borrowed list is changed")
	}
	if !j.isMap(owner) && j.inPlace(place, j.TypesInfo.Uses[owner]) > 1 {
		j.no(place, "a list is changed at a place found by reading it")
	}
	if set, ok := j.parents[place].(*ast.AssignStmt); j.isMap(owner) && (!ok || set.Tok != token.ASSIGN) {
		for n := range ast.Preorder(at.Index) {
			switch n.(type) {
			case *ast.IndexExpr, *ast.SelectorExpr, *ast.CallExpr:
				j.no(place, "a map is updated at a key found by a call or another place")
			}
		}
	}
}

func (j *judge) inPlace(place ast.Expr, owner types.Object) (times int) {
	ast.Inspect(place, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok && j.TypesInfo.Uses[id] == owner {
			times++
		}
		return true
	})
	return times
}

func (j *judge) changesWhatItReads(loop *ast.RangeStmt, owner types.Object) bool {
	if value, ok := loop.Value.(*ast.Ident); !j.isMap(loop.X) && loop.Key != nil && (loop.Value == nil || ok && value.Name == "_") {
		return false
	}
	found := false
	ast.Inspect(loop.Body, func(n ast.Node) bool {
		var places []ast.Expr
		switch n := n.(type) {
		case *ast.AssignStmt:
			places = n.Lhs
		case *ast.IncDecStmt:
			places = []ast.Expr{n.X}
		case *ast.UnaryExpr:
			if j.scanAddress(n) {
				places = []ast.Expr{n.X}
			}
		case *ast.SliceExpr:
			if j.fillsFromInput(n) {
				places = []ast.Expr{n.X}
			}
		case *ast.CallExpr:
			if j.builtin(n) == "delete" {
				places = n.Args[:1]
			}
		}
		found = found || slices.ContainsFunc(places, func(place ast.Expr) bool { return j.inPlace(place, owner) > 0 })
		return true
	})
	return found
}
