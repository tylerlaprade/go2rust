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
	return builtinName(j.TypesInfo, c)
}

func builtinName(info *types.Info, c *ast.CallExpr) string {
	id, ok := ast.Unparen(c.Fun).(*ast.Ident)
	if !ok {
		return ""
	}
	if _, ok := info.Uses[id].(*types.Builtin); !ok {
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
		stands = name == "len" || name == "append" && j.grows(parent) || name == "make" && (parent.Tok == token.DEFINE || j.replaces(parent)) && j.makes(c)
	case *ast.ValueSpec:
		stands = name == "len" || name == "make" && j.makes(c)
	case *ast.KeyValueExpr, *ast.CompositeLit:
		stands = name == "len" || name == "make" && j.fillsField(c) && j.makes(c)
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
	if namedRows(j.TypesInfo.TypeOf(c)) {
		return j.movesRow(c)
	}
	if networkList(j.TypesInfo.TypeOf(c)) {
		for _, x := range c.Args[1:] {
			if j.object(x) == nil || !network(j.TypesInfo.TypeOf(x)) {
				return false
			}
		}
	}
	if j.heldList(s.Lhs[0]) {
		return j.heldGrowth(s.Lhs[0], c)
	}
	to, named := s.Lhs[0].(*ast.Ident)
	from, same := c.Args[0].(*ast.Ident)
	return named && same && j.TypesInfo.Uses[to] == j.TypesInfo.Uses[from] && len(c.Args) > 1 && !c.Ellipsis.IsValid() && unnamed(j.TypesInfo.TypeOf(to))
}

func lastLeftOut(part *ast.SliceExpr) ast.Expr {
	if part.Low != nil || part.High == nil || part.Slice3 {
		return nil
	}
	high, ok := ast.Unparen(part.High).(*ast.BinaryExpr)
	if !ok || high.Op != token.SUB {
		return nil
	}
	length, ok := ast.Unparen(high.X).(*ast.CallExpr)
	one, literal := ast.Unparen(high.Y).(*ast.BasicLit)
	if !ok || len(length.Args) != 1 || !literal || one.Value != "1" {
		return nil
	}
	return length
}

func (j *judge) shrinks(s *ast.AssignStmt) bool {
	if s.Tok != token.ASSIGN || len(s.Lhs) != 1 || len(s.Rhs) != 1 {
		return false
	}
	to := s.Lhs[0]
	part, ok := ast.Unparen(s.Rhs[0]).(*ast.SliceExpr)
	if !ok || !j.samePart(to, part.X) || borrowedList(j.TypesInfo.TypeOf(to)) == nil || !j.many(j.TypesInfo.TypeOf(to)) {
		return false
	}
	length := lastLeftOut(part)
	if length == nil || j.builtin(length) != "len" || !j.samePart(to, length.(*ast.CallExpr).Args[0]) {
		return false
	}
	if j.heldList(to) {
		return !j.foundByReading(to, to)
	}
	id, ok := ast.Unparen(to).(*ast.Ident)
	return ok && !j.loans[j.object(id)] && j.object(id).Parent() != j.Types.Scope() && unnamed(j.TypesInfo.TypeOf(id))
}

func (j *judge) leavesOutLast(part *ast.SliceExpr) bool {
	s, ok := j.reader.parents[j.reader.outer(part)].(*ast.AssignStmt)
	return ok && j.shrinks(s)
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
	if !unnamed(t) && !(namedRows(t) && len(c.Args) == 2) || !j.many(t) || networkList(t) {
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
	fits := n.Value == nil && (types.Identical(n.Type, types.Typ[types.Int]) || is(n.Type, types.IsInteger) && j.TypesSizes.Sizeof(n.Type) < 8) || j.between(c.Args[1], 0, 1000000)
	return fits && (open(list.Elem()) || j.size(list.Elem()) > 0)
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
	if namedRows(j.TypesInfo.TypeOf(at.X)) {
		return
	}
	if row, ok := at.X.(*ast.IndexExpr); ok && namedRows(j.TypesInfo.TypeOf(row.X)) {
		return
	}
	owner, ok := at.X.(*ast.Ident)
	held := j.heldList(at.X) || j.lentWhole(at.X)
	if !held && (!ok || !unnamed(j.TypesInfo.TypeOf(owner))) {
		j.no(place, "a list or map is changed that no variable holds")
		return
	}
	if borrowedList(j.TypesInfo.TypeOf(at)) != nil {
		set, ok := j.parents[place].(*ast.AssignStmt)
		if !ok || !j.grows(set) && !j.shrinks(set) && !j.replaces(set) {
			j.no(at, "a row is replaced by a list that could be shared")
		}
	}
	if j.ownsRecords(j.TypesInfo.TypeOf(at.X)) && ast.Unparen(place) != ast.Expr(at) {
		j.changedInSlot(place, at)
		if held {
			return
		}
	} else if j.isMap(at.X) {
		j.updatedAtKey(place, at)
		if held {
			return
		}
	}
	if held {
		j.heldElement(place, at)
		return
	}
	if j.loans[j.TypesInfo.Uses[owner]] {
		j.no(place, "a borrowed list is changed")
	}
	if !j.isMap(owner) && j.inPlace(place, j.TypesInfo.Uses[owner]) > 1 {
		j.no(place, "a list is changed at a place found by reading it")
	}
}

func (j *judge) changedInSlot(place ast.Expr, at *ast.IndexExpr) {
	for n := range ast.Preorder(at.Index) {
		switch n.(type) {
		case *ast.IndexExpr, *ast.CallExpr:
			j.no(place, "a map is updated at a key found by a call or another place")
			return
		}
	}
	if set, ok := j.parents[place].(*ast.AssignStmt); ok && (len(set.Lhs) != 1 || slices.ContainsFunc(set.Rhs, j.callsTheProgram)) {
		j.no(place, "a record in a map is changed by what a call gives, or together with something else")
	}
}

func (j *judge) updatedAtKey(place ast.Expr, at *ast.IndexExpr) {
	if set, ok := j.parents[place].(*ast.AssignStmt); !ok || set.Tok != token.ASSIGN {
		for n := range ast.Preorder(at.Index) {
			if c, ok := n.(*ast.CallExpr); ok && j.TypesInfo.Types[c.Fun].IsType() {
				continue
			}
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
		found = found || slices.ContainsFunc(j.changes(n), func(place ast.Expr) bool { return j.inPlace(place, owner) > 0 })
		return true
	})
	return found
}
