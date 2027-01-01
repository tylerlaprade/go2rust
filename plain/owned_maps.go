package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"

	"golang.org/x/tools/go/packages"
)

type lookupKind int

const (
	insideTest lookupKind = iota
	pastTest
	added
	certainly
	eachOne
)

type lookup struct {
	kind  lookupKind
	item  *types.Var
	found *types.Var
	at    *ast.IndexExpr
	over  ast.Expr
	set   *ast.AssignStmt
	test  *ast.IfStmt
	loop  *ast.RangeStmt
	fresh ast.Expr
	where []ast.Stmt
}

type ownedMaps struct {
	mapped    map[*types.Named]bool
	elsewhere map[*types.Named][]ast.Node
	lookups   map[ast.Stmt]*lookup
	found     map[*types.Var]*lookup
	cursors   map[*types.Var]*types.Var
	planned   map[*ast.Ident]bool
	bodies    map[*types.Func]*ast.FuncDecl
}

func (k *lookup) owner() ast.Expr {
	if k.at != nil {
		return k.at.X
	}
	return k.over
}

func (l *lender) planOwnedMaps(pkgs []*packages.Package) {
	l.ownedMaps = ownedMaps{map[*types.Named]bool{}, map[*types.Named][]ast.Node{}, map[ast.Stmt]*lookup{}, map[*types.Var]*lookup{}, map[*types.Var]*types.Var{}, map[*ast.Ident]bool{}, map[*types.Func]*ast.FuncDecl{}}
	for _, p := range pkgs {
		for _, tv := range p.TypesInfo.Types {
			if n := l.mapRecord(tv.Type); n != nil && n.TypeArgs().Len() == 0 {
				l.mapped[n] = true
			}
		}
	}
	if len(l.mapped) == 0 {
		return
	}
	for _, p := range pkgs {
		for _, f := range p.Syntax {
			for n := range ast.Preorder(f) {
				l.readLookup(p.TypesInfo, n)
			}
		}
	}
	for v, one := range l.found {
		if one.found != nil && slices.ContainsFunc(l.uses[one.found], func(id *ast.Ident) bool { return !l.planned[id] }) {
			delete(l.found, v)
			continue
		}
		l.borrowing[v] = true
	}
	for v := range l.cursors {
		l.borrowing[v] = true
	}
}

func (l *lender) mapRecord(t types.Type) *types.Named {
	if t == nil {
		return nil
	}
	m, ok := t.Underlying().(*types.Map)
	if !ok || !l.recordPointer(m.Elem()) {
		return nil
	}
	return pointedRecord(m.Elem())
}

func (l *lender) slot(info *types.Info, x ast.Expr) *ast.IndexExpr {
	at, ok := ast.Unparen(x).(*ast.IndexExpr)
	if !ok || !l.mapped[l.mapRecord(info.TypeOf(at.X))] {
		return nil
	}
	return at
}

func (l *lender) readLookup(info *types.Info, n ast.Node) {
	switch v := n.(type) {
	case *ast.FuncDecl:
		l.bodies[info.Defs[v.Name].(*types.Func)] = v
	case *ast.BlockStmt:
		l.readLookups(info, v.List)
	case *ast.CaseClause:
		l.readLookups(info, v.Body)
	case *ast.IfStmt:
		if k := l.newLookup(info, v.Init); k != nil {
			l.testedInside(info, k, v)
		}
	case *ast.RangeStmt:
		value, ok := v.Value.(*ast.Ident)
		if !ok || value.Name == "_" || v.Tok != token.DEFINE || !l.mapped[l.mapRecord(info.TypeOf(v.X))] {
			return
		}
		l.addLookup(&lookup{kind: eachOne, item: info.Defs[value].(*types.Var), over: v.X, loop: v, where: v.Body.List})
	case *ast.AssignStmt:
		if v.Tok != token.DEFINE || len(v.Lhs) != 1 || len(v.Rhs) != 1 {
			return
		}
		to, _ := info.Defs[v.Lhs[0].(*ast.Ident)].(*types.Var)
		from, ok := ast.Unparen(v.Rhs[0]).(*ast.Ident)
		if ok && to != nil && l.mapped[pointedRecord(to.Type())] {
			if start, ok := info.Uses[from].(*types.Var); ok {
				l.cursors[to] = start
			}
		}
	}
}

func (l *lender) addLookup(k *lookup) {
	l.found[k.item] = k
	for _, s := range []ast.Stmt{k.set, k.test, k.loop} {
		switch s := s.(type) {
		case *ast.AssignStmt:
			if s != nil {
				l.lookups[s] = k
			}
		case *ast.IfStmt:
			if s != nil {
				l.lookups[s] = k
			}
		case *ast.RangeStmt:
			if s != nil {
				l.lookups[s] = k
			}
		}
	}
}

func (l *lender) newLookup(info *types.Info, s ast.Stmt) *lookup {
	set, ok := s.(*ast.AssignStmt)
	if !ok || set.Tok != token.DEFINE || len(set.Lhs) > 2 || len(set.Rhs) != 1 {
		return nil
	}
	at := l.slot(info, set.Rhs[0])
	item, _ := info.Defs[set.Lhs[0].(*ast.Ident)].(*types.Var)
	if at == nil || item == nil {
		return nil
	}
	k := &lookup{item: item, at: at, set: set}
	if len(set.Lhs) == 2 {
		id := set.Lhs[1].(*ast.Ident)
		k.found, _ = info.ObjectOf(id).(*types.Var)
		l.planned[id] = true
	}
	return k
}

func (l *lender) saysThere(info *types.Info, k *lookup, cond ast.Expr) (there, known bool) {
	names := func(x ast.Expr, v *types.Var) *ast.Ident {
		id, ok := ast.Unparen(x).(*ast.Ident)
		if !ok || v == nil || info.Uses[id] != types.Object(v) {
			return nil
		}
		return id
	}
	switch v := ast.Unparen(cond).(type) {
	case *ast.Ident:
		if id := names(v, k.found); id != nil {
			l.planned[id] = true
			return true, true
		}
	case *ast.UnaryExpr:
		if id := names(v.X, k.found); id != nil && v.Op == token.NOT {
			l.planned[id] = true
			return false, true
		}
	case *ast.BinaryExpr:
		place := besideNil(info, v)
		if place != nil && names(place, k.item) != nil && (v.Op == token.EQL || v.Op == token.NEQ) {
			l.planned[names(place, k.item)] = true
			return v.Op == token.NEQ, true
		}
	}
	return false, false
}

func (l *lender) readLookups(info *types.Info, list []ast.Stmt) {
	for i, s := range list[:max(0, len(list)-1)] {
		k := l.newLookup(info, s)
		if k == nil {
			continue
		}
		k.where = list[i+1:]
		test, ok := list[i+1].(*ast.IfStmt)
		if ok && test.Init == nil {
			if l.testedInside(info, k, test) || l.testedBefore(info, k, test) {
				continue
			}
		}
		if k.found == nil && readsAtOnce(info, list[i+1], k.item) {
			k.kind = certainly
			l.addLookup(k)
		}
	}
}

func (l *lender) testedInside(info *types.Info, k *lookup, test *ast.IfStmt) bool {
	all := conjuncts(test.Cond)
	there, known := l.saysThere(info, k, all[0])
	if !known || !there && (test.Else == nil || len(all) > 1) {
		return false
	}
	region := test.Body.List
	if !there {
		other, ok := test.Else.(*ast.BlockStmt)
		if !ok {
			return false
		}
		region = other.List
	}
	for _, id := range l.uses[k.item] {
		in := id.Pos() >= test.Cond.Pos() && id.Pos() < test.Cond.End()
		for _, s := range region {
			in = in || id.Pos() >= s.Pos() && id.Pos() < s.End()
		}
		if !in {
			return false
		}
	}
	k.kind, k.test, k.where = insideTest, test, region
	l.addLookup(k)
	return true
}

func (l *lender) testedBefore(info *types.Info, k *lookup, test *ast.IfStmt) bool {
	there, known := l.saysThere(info, k, test.Cond)
	if !known || there || test.Else != nil {
		return false
	}
	k.test, k.where = test, k.where[1:]
	if leavesAlways(info, test.Body) && !mentions(info, test.Body, k.item) {
		k.kind = pastTest
		l.addLookup(k)
		return true
	}
	if len(test.Body.List) != 2 {
		return false
	}
	makes, first := test.Body.List[0].(*ast.AssignStmt)
	keeps, second := test.Body.List[1].(*ast.AssignStmt)
	if !first || !second || makes.Tok != token.ASSIGN || keeps.Tok != token.ASSIGN || len(makes.Lhs) != 1 || len(keeps.Lhs) != 1 || len(makes.Rhs) != 1 || len(keeps.Rhs) != 1 {
		return false
	}
	to, one := makes.Lhs[0].(*ast.Ident)
	from, other := keeps.Rhs[0].(*ast.Ident)
	if !one || !other || info.Uses[to] != types.Object(k.item) || info.Uses[from] != types.Object(k.item) || types.ExprString(keeps.Lhs[0]) != types.ExprString(k.at) || holdsCall(k.at) {
		return false
	}
	k.kind, k.fresh = added, makes.Rhs[0]
	l.planned[to], l.planned[from] = true, true
	l.addLookup(k)
	return true
}

func holdsCall(x ast.Node) bool {
	for n := range ast.Preorder(x) {
		if _, ok := n.(*ast.CallExpr); ok {
			return true
		}
	}
	return false
}

func mentions(info *types.Info, n ast.Node, v *types.Var) bool {
	for n := range ast.Preorder(n) {
		if id, ok := n.(*ast.Ident); ok && info.Uses[id] == types.Object(v) {
			return true
		}
	}
	return false
}

func leavesAlways(info *types.Info, body *ast.BlockStmt) bool {
	if len(body.List) == 0 {
		return false
	}
	switch v := body.List[len(body.List)-1].(type) {
	case *ast.ReturnStmt:
		return true
	case *ast.BranchStmt:
		return v.Tok == token.BREAK || v.Tok == token.CONTINUE
	case *ast.ExprStmt:
		c, ok := v.X.(*ast.CallExpr)
		if !ok {
			return false
		}
		id, ok := c.Fun.(*ast.Ident)
		return ok && info.Uses[id] == types.Universe.Lookup("panic")
	}
	return false
}

func readsAtOnce(info *types.Info, s ast.Stmt, v *types.Var) bool {
	var part ast.Node = s
	switch s := s.(type) {
	case *ast.AssignStmt, *ast.IncDecStmt, *ast.ReturnStmt, *ast.ExprStmt:
	case *ast.IfStmt:
		if s.Init != nil {
			return false
		}
		part = s.Cond
	default:
		return false
	}
	var reads func(ast.Node) bool
	reads = func(n ast.Node) bool {
		found := false
		ast.Inspect(n, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.FuncLit:
				return false
			case *ast.BinaryExpr:
				if n.Op == token.LAND || n.Op == token.LOR {
					found = found || reads(n.X)
					return false
				}
			case *ast.SelectorExpr:
				id, ok := ast.Unparen(n.X).(*ast.Ident)
				pick := info.Selections[n]
				if ok && info.Uses[id] == types.Object(v) && pick != nil && pick.Kind() == types.FieldVal {
					found = true
				}
			}
			return !found
		})
		return found
	}
	var calls []*ast.CallExpr
	for n := range ast.Preorder(part) {
		c, ok := n.(*ast.CallExpr)
		if !ok || info.Types[c.Fun].IsType() || info.Types[c.Fun].IsBuiltin() {
			continue
		}
		calls = append(calls, c)
	}
	switch len(calls) {
	case 0:
		return reads(part)
	case 1:
		return slices.ContainsFunc(calls[0].Args, func(x ast.Expr) bool { return reads(x) })
	}
	return false
}

func (l *lender) needsAtOnce(fn *types.Func, v *types.Var) bool {
	d := l.bodies[fn]
	for pkg, info := range l.info {
		if d != nil && pkg == fn.Pkg() && len(d.Body.List) > 0 {
			return readsAtOnce(info, d.Body.List[0], v)
		}
	}
	return false
}

func (l *lender) storesOwned(pkg *types.Package, set *ast.AssignStmt) bool {
	if set.Tok != token.ASSIGN || len(set.Lhs) != 1 || len(set.Rhs) != 1 || l.slot(l.info[pkg], set.Lhs[0]) == nil {
		return false
	}
	id, named := ast.Unparen(set.Rhs[0]).(*ast.Ident)
	return l.fresh(pkg, set.Rhs[0]) || named && (l.planned[id] || l.storedLast(pkg, id, set))
}

func (l *lender) storedLast(pkg *types.Package, id *ast.Ident, set *ast.AssignStmt) bool {
	v, _ := l.info[pkg].Uses[id].(*types.Var)
	if !l.kept[v] || slices.ContainsFunc(l.uses[v], func(other *ast.Ident) bool {
		return other.Pos() > id.Pos() || other.Pos() < id.Pos() && other.Pos() >= set.Pos()
	}) {
		return false
	}
	for n := l.parents[set]; n != nil; n = l.parents[n] {
		if n.Pos() <= v.Pos() && v.Pos() < n.End() {
			return true
		}
		switch n.(type) {
		case *ast.ForStmt, *ast.RangeStmt, *ast.FuncLit:
			return false
		}
	}
	return false
}

func (l *lender) inMapLiteral(pkg *types.Package, x ast.Expr) bool {
	pair, ok := l.parents[l.outer(x)].(*ast.KeyValueExpr)
	if !ok || pair.Value != l.outer(x) {
		return false
	}
	list, ok := l.parents[pair].(*ast.CompositeLit)
	return ok && l.mapped[l.mapRecord(l.info[pkg].TypeOf(list))]
}

func (l *lender) ownedAtOnce(pkg *types.Package, x ast.Expr) bool {
	if l.inMapLiteral(pkg, x) {
		return true
	}
	set, ok := l.parents[l.outer(x)].(*ast.AssignStmt)
	if !ok {
		return false
	}
	if len(set.Lhs) == 1 && l.storesOwned(pkg, set) {
		return true
	}
	return slices.ContainsFunc(set.Lhs, func(to ast.Expr) bool {
		id, ok := to.(*ast.Ident)
		return ok && l.planned[id] && l.info[pkg].Uses[id] != nil && len(set.Lhs) == 1
	})
}

func (l *lender) slotUse(pkg *types.Package, at *ast.IndexExpr) pointerUse {
	x := l.outer(at)
	switch p := l.parents[x].(type) {
	case *ast.AssignStmt:
		if k := l.lookups[p]; k != nil && k.at == at {
			return pointerUse{fine: l.borrowing[k.item], writes: k.kind == added || l.mutable[k.item]}
		}
		if len(p.Lhs) == 2 && len(p.Rhs) == 1 && p.Rhs[0] == x {
			id, ok := p.Lhs[0].(*ast.Ident)
			return pointerUse{fine: ok && id.Name == "_"}
		}
		return pointerUse{fine: p.Lhs[0] == x && l.storesOwned(pkg, p), writes: true}
	case *ast.BinaryExpr:
		return pointerUse{fine: besideNil(l.info[pkg], p) != nil}
	case *ast.CallExpr:
		to := l.argument(pkg, x)
		return pointerUse{fine: to != nil && l.needsAtOnce(l.called(pkg, p), to), to: to}
	}
	return pointerUse{}
}

func (l *lender) slotCovered(pkg *types.Package, at *ast.IndexExpr) bool {
	use := l.slotUse(pkg, at)
	switch p := l.parents[l.outer(at)].(type) {
	case *ast.SelectorExpr:
		r := l.follow(pkg, at)
		use = l.reach(r)
		if r.method != nil && use.to != nil && !r.part && !l.needsAtOnce(r.method, use.to) {
			return false
		}
	case *ast.StarExpr:
		use = l.reach(l.follow(pkg, p))
	}
	return use.fine && !use.inner && !use.returned && (use.to == nil || l.borrowing[use.to])
}

func (l *lender) handedOn(pkg *types.Package, id *ast.Ident, set *ast.AssignStmt) pointerUse {
	if l.planned[id] {
		return pointerUse{fine: true}
	}
	if len(set.Lhs) != 1 || len(set.Rhs) != 1 {
		return pointerUse{}
	}
	if l.slot(l.info[pkg], set.Lhs[0]) != nil {
		return pointerUse{fine: l.storesOwned(pkg, set), given: true}
	}
	name, ok := set.Lhs[0].(*ast.Ident)
	if !ok {
		return pointerUse{}
	}
	to, _ := l.info[pkg].ObjectOf(name).(*types.Var)
	from, ok := ast.Unparen(set.Rhs[0]).(*ast.Ident)
	if !ok || l.cursors[to] == nil {
		return pointerUse{}
	}
	if set.Tok == token.DEFINE {
		return pointerUse{fine: true, to: to}
	}
	item, _ := l.info[pkg].Uses[from].(*types.Var)
	if set.Tok != token.ASSIGN || l.found[item] == nil || !l.borrowing[item] {
		return pointerUse{}
	}
	if from == id {
		return pointerUse{fine: true, to: to}
	}
	return pointerUse{fine: true}
}

func (l *lender) goesThroughMutably(x ast.Expr) bool {
	loop, ok := l.parents[x].(*ast.RangeStmt)
	return ok && loop.X == x && l.lookups[loop] != nil && l.mutable[l.lookups[loop].item]
}

func (l *lender) strikeCursors() bool {
	changed := false
	for v, from := range l.cursors {
		if l.borrowing[v] && !l.borrowing[from] && !l.kept[from] {
			delete(l.borrowing, v)
			changed = true
		}
	}
	return changed
}

func (l *lender) knowsNil(info *types.Info, place ast.Expr) bool {
	id, ok := ast.Unparen(place).(*ast.Ident)
	return ok && l.planned[id] || l.slot(info, place) != nil
}
