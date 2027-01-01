package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
)

func (j *judge) holdsList(t types.Type) bool {
	if n, ok := types.Unalias(t).(*types.Named); ok && (n.Obj().Pkg() == nil || n.Obj().Pkg() != j.Types && j.local[n.Obj().Pkg().Path()] == "") {
		return false
	}
	record, ok := t.Underlying().(*types.Struct)
	if !ok {
		return false
	}
	holds := false
	value := j.locks.lockOf(t)
	for f := range record.Fields() {
		if value != nil && f.Origin() != value {
			holds = true
			continue
		}
		list := borrowedCollection(f.Type()) && j.many(f.Type()) || j.holdsList(f.Type())
		if f.Name() == "_" || !list && (!j.simple(f.Type()) && !j.sharedPointer(f.Type()) || long(f.Type())) {
			return false
		}
		holds = holds || list
	}
	return holds
}

func (j *judge) heldList(x ast.Expr) bool {
	t := j.TypesInfo.TypeOf(x)
	if t == nil || !borrowedCollection(t) || !j.many(t) {
		return false
	}
	root, way := j.rootOf(x)
	v, ok := root.(*types.Var)
	return ok && (len(way) > 0 || j.lentWhole(x)) && v.Parent() != v.Pkg().Scope() && !j.throughMap(x)
}

func (j *judge) lentWhole(x ast.Expr) bool {
	star, ok := ast.Unparen(x).(*ast.StarExpr)
	return ok && j.lentCollection(j.TypesInfo.TypeOf(star.X))
}

func (j *judge) throughMap(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		if at, ok := n.(*ast.IndexExpr); ok && j.isMap(at.X) {
			return true
		}
	}
	return false
}

func (j *judge) namesField(e ast.Expr) bool {
	v, ok := j.object(e).(*types.Var)
	return ok && v.IsField()
}

func (j *judge) heldListUse(e ast.Expr) bool {
	switch p := j.parents[e].(type) {
	case *ast.IndexExpr:
		return p.X == e
	case *ast.RangeStmt:
		return p.X == e
	case *ast.CallExpr:
		name := j.builtin(p)
		return j.lends(p, e) || slices.Contains([]string{"len", "append", "delete"}, name) && p.Args[0] == e
	case *ast.AssignStmt:
		return p.Lhs[0] == e && (j.grows(p) || j.shrinks(p) || j.replaces(p))
	case *ast.SliceExpr:
		return p.X == e && j.leavesOutLast(p)
	}
	return false
}

func (j *judge) freshList(x ast.Expr) bool {
	_, literal := x.(*ast.CompositeLit)
	return literal || j.builtin(x) == "make" || j.returnsList(x)
}

func (j *judge) replaces(s *ast.AssignStmt) bool {
	return s.Tok == token.ASSIGN && len(s.Lhs) == 1 && len(s.Rhs) == 1 && (j.heldList(s.Lhs[0]) || j.lentWhole(s.Lhs[0])) && j.freshList(s.Rhs[0])
}

func (j *judge) fillsField(x ast.Expr) bool {
	at := j.parents[x]
	if pair, ok := at.(*ast.KeyValueExpr); ok && pair.Value == x {
		at = j.parents[pair]
	}
	record, ok := at.(*ast.CompositeLit)
	if !ok {
		return false
	}
	_, ok = j.TypesInfo.TypeOf(record).Underlying().(*types.Struct)
	return ok
}

func (j *judge) staysPut(e ast.Expr) bool {
	if j.namesField(e) {
		return true
	}
	written := func(x ast.Expr) bool {
		_, ok := ast.Unparen(x).(*ast.CompositeLit)
		return ok
	}
	set := func(names, values []ast.Expr) bool {
		if len(names) != len(values) {
			return false
		}
		if i := slices.Index(names, e); i >= 0 {
			return written(values[i])
		}
		return written(e)
	}
	switch p := j.parents[e].(type) {
	case *ast.TypeSpec:
		return true
	case *ast.ParenExpr:
		return j.staysPut(p)
	case *ast.SelectorExpr:
		return p.X == e
	case *ast.UnaryExpr:
		return p.Op == token.AND && j.lentPointer(j.TypesInfo.TypeOf(p))
	case *ast.KeyValueExpr, *ast.CompositeLit:
		return written(e)
	case *ast.AssignStmt:
		return (p.Tok == token.DEFINE || len(p.Lhs) == 1) && set(p.Lhs, p.Rhs)
	case *ast.ValueSpec:
		return len(p.Values) == 0 && !j.holdsMap(j.TypesInfo.TypeOf(e)) || set(identsOf(p.Names), p.Values)
	}
	return false
}

func (j *judge) samePart(a, b ast.Expr) bool {
	a, b = ast.Unparen(a), ast.Unparen(b)
	switch v := a.(type) {
	case *ast.Ident:
		return j.object(v) != nil && j.object(v) == j.object(b)
	case *ast.StarExpr:
		return j.samePart(v.X, pointee(b))
	case *ast.SelectorExpr:
		other, ok := b.(*ast.SelectorExpr)
		return ok && j.TypesInfo.Uses[v.Sel] == j.TypesInfo.Uses[other.Sel] && j.samePart(pointee(v.X), pointee(other.X))
	case *ast.IndexExpr:
		other, ok := b.(*ast.IndexExpr)
		return ok && j.samePart(v.X, other.X) && j.sameIndex(v.Index, other.Index)
	}
	return false
}

func (j *judge) sameIndex(a, b ast.Expr) bool {
	if one, two := j.TypesInfo.Types[a].Value, j.TypesInfo.Types[b].Value; one != nil || two != nil {
		return one != nil && two != nil && one.Kind() == two.Kind() && constant.Compare(one, token.EQL, two)
	}
	return !j.callsFunction(a) && j.samePart(a, b)
}

func (j *judge) readsPart(x, part ast.Expr) bool {
	found := false
	ast.Inspect(x, func(n ast.Node) bool {
		at, ok := n.(ast.Expr)
		if !ok || found {
			return !found
		}
		if root, _ := j.rootOf(at); root == nil {
			return true
		}
		found = j.overlap(at, part) || j.foundByReading(at, part)
		return false
	})
	return found
}

func (j *judge) foundByReading(place, part ast.Expr) bool {
	for n := range ast.Preorder(place) {
		if at, ok := n.(*ast.IndexExpr); ok && (j.readsPart(at.Index, part) || j.callsFunction(at.Index) && j.readsRootOf(at.Index, part)) {
			return true
		}
	}
	return false
}

func (j *judge) changesPlace(x, place ast.Expr) bool {
	return slices.ContainsFunc(j.changesWithin(x), func(changed ast.Expr) bool { return j.overlap(changed, place) })
}

func (j *judge) heldGrowth(to ast.Expr, c *ast.CallExpr) bool {
	if len(c.Args) < 2 || c.Ellipsis.IsValid() || !j.samePart(to, c.Args[0]) || j.foundByReading(to, to) {
		return false
	}
	_, inRow := ast.Unparen(to).(*ast.IndexExpr)
	return !slices.ContainsFunc(c.Args[1:], func(x ast.Expr) bool {
		return j.changesPlace(x, to) || inRow && (j.readsPart(x, to) || j.callsFunction(x) && j.readsRootOf(x, to))
	})
}

func (j *judge) heldElement(place ast.Expr, at *ast.IndexExpr) {
	if root, _ := j.rootOf(at.X); j.loans[root] {
		j.no(place, "a borrowed list is changed")
	}
	if j.foundByReading(place, at.X) {
		j.no(place, "a list is changed at a place found by reading it")
	}
	if set, ok := j.parents[place].(*ast.AssignStmt); ok && slices.ContainsFunc(set.Rhs, func(x ast.Expr) bool { return j.changesPlace(x, at.X) }) {
		j.no(place, "a list is changed by a call that its own assignment waits for")
	}
}

func (j *judge) loopChangesHeldList(loop *ast.RangeStmt) bool {
	value, ok := loop.Value.(*ast.Ident)
	if !j.heldList(loop.X) || !j.isMap(loop.X) && (!ok || value.Name == "_") {
		return false
	}
	for n := range ast.Preorder(loop.Body) {
		if slices.ContainsFunc(j.changes(n), func(place ast.Expr) bool { return j.overlap(place, loop.X) }) {
			return true
		}
	}
	return false
}

func (j *judge) lendsLists(c *ast.CallExpr) {
	places := j.changedPlaces(c)
	for _, x := range c.Args {
		if !j.heldList(x) && !j.lends(c, x) {
			continue
		}
		if slices.ContainsFunc(places, func(place ast.Expr) bool { return j.overlap(place, x) }) || slices.ContainsFunc(c.Args, func(other ast.Expr) bool { return j.changesPlace(other, x) }) {
			j.no(c, "a call is lent a list that it changes")
		}
	}
}
