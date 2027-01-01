package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

func (j *judge) slotAt(x ast.Expr) *ast.IndexExpr {
	at, ok := ast.Unparen(x).(*ast.IndexExpr)
	if !ok || j.TypesInfo.TypeOf(at.X) == nil || !j.ownsRecords(j.TypesInfo.TypeOf(at.X)) {
		return nil
	}
	return at
}

func (j *judge) ownsRecords(t types.Type) bool {
	m, ok := t.Underlying().(*types.Map)
	return ok && j.mapped[pointedRecord(m.Elem())] && j.lentPointer(m.Elem())
}

func (j *judge) checkOwnedMaps() {
	if len(j.mapped) == 0 {
		return
	}
	here := func(n ast.Node) bool {
		return slices.ContainsFunc(j.Syntax, func(f *ast.File) bool { return f.FileStart <= n.Pos() && n.Pos() < f.FileEnd })
	}
	for _, nodes := range j.elsewhere {
		for _, n := range nodes {
			if here(n) {
				j.no(n, "a record kept in a map is also held, passed on or compared here")
			}
		}
	}
	for s, k := range j.lookups {
		if here(s) && j.ownsRecords(j.TypesInfo.TypeOf(k.owner())) {
			j.checkLookup(k)
		}
	}
	for v, from := range j.cursors {
		if j.lentPointer(v.Type()) && here(j.reader.uses[v][0]) {
			j.keepsApart(v, v, from, nil)
		}
	}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch v := n.(type) {
			case *ast.GoStmt, *ast.FuncLit:
				for inner := range ast.Preorder(v) {
					if x, ok := inner.(ast.Expr); ok && j.TypesInfo.TypeOf(x) != nil && j.ownsRecords(j.TypesInfo.TypeOf(x)) {
						j.no(x, "a map that holds records is used in a function written in place")
					}
				}
			case *ast.CompositeLit:
				if j.ownsRecords(j.TypesInfo.TypeOf(v)) {
					for _, pair := range v.Elts {
						value := pair.(*ast.KeyValueExpr).Value
						if !j.reader.fresh(j.Types, value) {
							j.no(value, "a map literal needs a new record for each key")
						}
					}
				}
			case *ast.TypeSpec:
				if t := j.TypesInfo.Defs[v.Name].Type(); isStruct(t) && j.holdsOwnedMap(t) {
					if j.holdsLock(t) {
						j.no(v, "a map that holds records is kept beside a lock")
					}
					if j.nestsElsewhere(t) {
						j.no(v, "records reach their own type through a map and another record")
					}
				}
			case *ast.Ident:
				if obj, ok := j.TypesInfo.Defs[v].(*types.Var); ok && obj.Parent() == j.Types.Scope() && j.holdsOwnedMap(obj.Type()) {
					j.no(v, "a map that holds records is a package variable")
				}
			}
		}
	}
}

func (j *judge) holdsOwnedMap(t types.Type) bool {
	if j.ownsRecords(t) {
		return true
	}
	record, ok := t.Underlying().(*types.Struct)
	if !ok {
		return false
	}
	for f := range record.Fields() {
		if j.holdsOwnedMap(f.Type()) {
			return true
		}
	}
	return false
}

func (j *judge) sameSlot(at, store *ast.IndexExpr) bool {
	key, _ := j.object(at.Index).(*types.Var)
	if j.TypesInfo.Types[at.Index].Value == nil && (key == nil || !j.plainLocal(key)) {
		return false
	}
	return j.samePart(at, store)
}

func (j *judge) checkLookup(k *lookup) {
	item, place := k.item, k.owner()
	root, _ := j.rootOf(place)
	v, ok := root.(*types.Var)
	if !ok || v.Parent() == j.Types.Scope() {
		j.no(place, "a record is found in a map that no variable here holds")
		return
	}
	if k.at != nil && (holdsCall(k.at) || k.kind == added && len(j.changesWithin(k.fresh)) > 0) {
		j.no(k.at, "a record is found by a key or beside a value that a call works out")
	}
	if k.kind == added {
		if !j.sameSlot(k.at, k.store) {
			j.no(k.store, "the record is not known to go back under the same key in the same map")
		}
		if !j.reader.fresh(j.Types, k.fresh) {
			j.no(k.fresh, "a map needs a new record for a missing key")
		}
		if j.readsPart(k.fresh, place) {
			j.no(k.fresh, "a record is made by reading the map that it goes into")
		}
	}
	changes := j.reader.mutable[item] || k.kind == added
	if changes && (j.loans[v] || j.insideShared(place) || j.throughCell(place)) {
		j.no(place, "a record is changed in a map that is only lent here")
	}
	j.keepsApart(item, item, v, place)
}

func (j *judge) inSlot(x ast.Expr) *ast.IndexExpr {
	for {
		if at := j.slotAt(x); at != nil {
			return at
		}
		switch v := ast.Unparen(x).(type) {
		case *ast.SelectorExpr:
			x = v.X
		case *ast.IndexExpr:
			x = v.X
		case *ast.StarExpr:
			x = v.X
		default:
			return nil
		}
	}
}

func (j *judge) lendsSlots(c *ast.CallExpr, all []lentPlace) {
	for _, one := range all {
		at := j.inSlot(one.place)
		if at == nil {
			continue
		}
		for _, x := range c.Args {
			if pointee(x) == one.place {
				continue
			}
			if j.callsTheProgram(x) {
				j.no(c, "a record is found in a map while a call works out another argument")
			}
			if one.mutable && j.readsPart(x, at.X) {
				j.no(c, "a record in a map is changed by a call that also reads the map")
			}
		}
	}
}

func (j *judge) keepsApart(borrowed, item, root *types.Var, place ast.Expr) {
	l := j.reader
	end := j.lastNeed(item)
	start := item.Pos()
	if k := j.found[item]; k != nil && k.test != nil && k.kind != insideTest {
		start = k.test.End()
	} else if k != nil && k.loop != nil {
		start, end = k.loop.Body.Pos(), k.loop.End()
	} else if k != nil && len(k.where) > 0 {
		start = k.set.End()
	}
	for _, id := range l.uses[root] {
		if id.Pos() <= start || id.Pos() >= end || j.movesCursor(id) || j.assignedToItem(item, id) {
			continue
		}
		var x ast.Expr = id
		if star, ok := l.parents[l.outer(id)].(*ast.StarExpr); ok {
			x = star
		}
		r := l.follow(j.Types, x)
		use := l.reach(r)
		changes := l.mutable[item] || use.writes || use.to != nil && l.mutable[use.to] || !use.fine
		if changes && (place == nil || j.overlap(r.place, place)) {
			j.no(id, "a record found in a map is still in use while something else reaches the map")
		}
	}
	if next := j.found[root]; next != nil && root != borrowed {
		if above, _ := j.rootOf(next.owner()); above != nil {
			if v, ok := above.(*types.Var); ok && v != root {
				j.keepsApart(borrowed, item, v, next.owner())
			}
		}
	}
	if from := j.cursors[root]; from != nil {
		j.keepsApart(borrowed, item, from, nil)
	}
}

func (j *judge) movesCursor(id *ast.Ident) bool {
	set, ok := j.reader.parents[id].(*ast.AssignStmt)
	return ok && set.Tok == token.ASSIGN && len(set.Lhs) == 1 && set.Lhs[0] == id && j.cursors[j.TypesInfo.Uses[id].(*types.Var)] != nil
}

func (j *judge) assignedToItem(item *types.Var, id *ast.Ident) bool {
	set, ok := j.reader.parents[j.reader.outer(id)].(*ast.AssignStmt)
	return ok && len(set.Lhs) == 1 && j.object(set.Lhs[0]) == types.Object(item)
}

func (j *judge) lastNeed(v *types.Var) token.Pos {
	l, last := j.reader, v.Pos()
	for _, id := range l.uses[v] {
		end := l.statementEnd(id)
		for n := l.parents[id]; n != nil && (v.Pos() < n.Pos() || n.End() <= v.Pos()); n = l.parents[n] {
			switch n.(type) {
			case *ast.ForStmt, *ast.RangeStmt:
				end = n.End()
			}
		}
		last = max(last, end)
	}
	return last
}

func (l *lender) statementEnd(x ast.Node) token.Pos {
	for {
		above := l.parents[x]
		if _, whole := x.(ast.Stmt); whole || above == nil {
			return x.End()
		}
		switch above.(type) {
		case *ast.IfStmt, *ast.ForStmt, *ast.RangeStmt, *ast.SwitchStmt, *ast.CaseClause:
			return x.End()
		}
		x = above
	}
}

func (j *judge) leftNil(x *ast.CompositeLit) bool {
	t := j.TypesInfo.TypeOf(x)
	if p, ok := types.Unalias(t).(*types.Pointer); ok {
		t = p.Elem()
	}
	record, ok := t.Underlying().(*types.Struct)
	if !ok || j.locks.lockOf(t) != nil {
		return false
	}
	given := map[*types.Var]ast.Expr{}
	for i, value := range x.Elts {
		field := record.Field(min(i, record.NumFields()-1))
		if pair, ok := value.(*ast.KeyValueExpr); ok {
			field, value = j.TypesInfo.Uses[pair.Key.(*ast.Ident)].(*types.Var), pair.Value
		}
		given[field.Origin()] = value
	}
	for f := range record.Fields() {
		value := given[f.Origin()]
		if j.holdsMap(f.Type()) && (value == nil || j.TypesInfo.Types[value].IsNil()) {
			return true
		}
	}
	return false
}

func (j *judge) holdsMap(t types.Type) bool {
	switch v := t.Underlying().(type) {
	case *types.Map:
		return true
	case *types.Struct:
		for f := range v.Fields() {
			if j.holdsMap(f.Type()) {
				return true
			}
		}
	}
	return false
}

func (j *judge) ownBranches(t types.Type) []*types.Var {
	record, ok := t.Underlying().(*types.Struct)
	if !ok {
		return nil
	}
	var all []*types.Var
	for f := range record.Fields() {
		if m, ok := f.Type().Underlying().(*types.Map); ok && j.ownsRecords(f.Type()) && pointedRecord(m.Elem()) == declaredType(t) {
			all = append(all, f)
		}
	}
	return all
}

func (j *judge) nestsElsewhere(t types.Type) bool {
	own := j.ownBranches(t)
	for f := range t.Underlying().(*types.Struct).Fields() {
		if !slices.Contains(own, f) && leadsToType(f.Type(), declaredType(t)) {
			return true
		}
	}
	return false
}

func leadsToType(from, to types.Type) bool {
	seen := map[types.Type]bool{}
	var leads func(types.Type) bool
	leads = func(t types.Type) bool {
		t = types.Unalias(t)
		if t == to {
			return true
		}
		if seen[t] {
			return false
		}
		seen[t] = true
		switch v := t.Underlying().(type) {
		case *types.Struct:
			for f := range v.Fields() {
				if leads(f.Type()) {
					return true
				}
			}
		case interface{ Elem() types.Type }:
			return leads(v.Elem())
		}
		return false
	}
	return leads(from)
}

func (e *writer) branching(name string, t types.Type) string {
	links := e.ownBranches(t)
	if len(links) == 0 {
		return ""
	}
	next := e.linkName(name)
	drains := func(from string) []string {
		var all []string
		for _, f := range links {
			all = append(all, from+"."+e.name(f)+".drain().map(|(_, "+next+")| "+next+")")
		}
		return all
	}
	own, its := drains("self"), drains(next)
	code := "\nimpl Drop for " + name + " {\nfn drop(&mut self) {\nlet mut rest: Vec<" + name + "> = " + own[0] + ".collect();\n"
	for _, more := range own[1:] {
		code += "rest.extend(" + more + ");\n"
	}
	code += "while let Some(" + surelyMut + next + ") = rest.pop() {\n"
	for _, more := range its {
		code += "rest.extend(" + more + ");\n"
	}
	return code + "}\n}\n}\n"
}

func (e *writer) slotMut(at *ast.IndexExpr) string {
	return e.changedMap(at.X) + ".get_mut(" + e.ref(at.Index) + ").unwrap()"
}

func (e *writer) changedMap(x ast.Expr) string {
	base, _ := e.destination(x, nil)
	return base
}

func (e *writer) changedPlace(x ast.Expr) string {
	if at := e.slotAt(x); at != nil {
		return e.slotMut(at)
	}
	if e.throughMap(x) {
		return e.changedMap(x)
	}
	return e.expr(x)
}

func (e *writer) lookedUp(k *lookup) string {
	changes := e.mutable[k.item]
	switch {
	case k.kind == added:
		return e.changedMap(k.at.X) + ".entry(" + e.value(k.at.Index) + ").or_insert_with(|| " + e.unwrapped(k.fresh) + ")"
	case k.kind == certainly && changes:
		return e.slotMut(k.at)
	case k.kind == certainly:
		return "&" + e.expr(k.at)
	case changes:
		return e.changedMap(k.at.X) + ".get_mut(" + e.ref(k.at.Index) + ")"
	}
	return e.expr(k.at.X) + ".get(" + e.ref(k.at.Index) + ")"
}

func (e *writer) unwrapped(x ast.Expr) string {
	code := e.expr(x)
	if _, literal := pointee(x).(*ast.CompositeLit); literal {
		code = strings.TrimSuffix(strings.TrimPrefix(code, "("), ")")
	}
	return code
}

func (e *writer) extendSlot(x ast.Expr, op token.Token, operand ast.Expr) string {
	at := e.inSlot(x)
	if at == nil || op != token.ADD_ASSIGN || !is(e.typ(x), types.IsString) || e.byteValue(x) || e.byteValue(operand) || e.kept(operand) != "" || e.readsPart(operand, at.X) {
		return ""
	}
	if _, field := ast.Unparen(x).(*ast.SelectorExpr); !field {
		return ""
	}
	place, _ := e.destination(x, nil)
	return place + " += " + e.ref(operand) + ";\n"
}

func (e *writer) usedAfterTest(k *lookup) bool {
	return slices.ContainsFunc(e.reader.uses[k.item], func(id *ast.Ident) bool { return !e.planned[id] })
}

func (e *writer) lookupStatement(k *lookup) string {
	name := e.name(k.item)
	if k.kind == certainly {
		return "let " + name + " = " + e.lookedUp(k) + ";\n"
	}
	if k.kind == added {
		if !e.usedAfterTest(k) {
			return e.lookedUp(k) + ";\n"
		}
		return "let " + name + " = " + e.lookedUp(k) + ";\n"
	}
	there := "let Some(" + name + ") = " + e.lookedUp(k)
	if !e.usedAfterTest(k) {
		there = e.membership(k.at)
	}
	if k.kind == pastTest {
		if !e.usedAfterTest(k) {
			return "if !" + there + " " + e.stmt(k.test.Body)
		}
		return there + " else " + strings.TrimSuffix(e.stmt(k.test.Body), "\n") + ";\n"
	}
	all := conjuncts(k.test.Cond)
	body, other := ast.Stmt(k.test.Body), k.test.Else
	if _, equal := e.testsAbsence(all[0]); equal {
		body, other = other, body
	}
	parts := []string{there}
	for _, one := range all[1:] {
		parts = append(parts, e.expr(one))
	}
	code := "if " + strings.Join(parts, " && ") + " " + e.stmt(body)
	if other != nil {
		code += "else " + e.stmt(other)
	}
	return code
}

func (e *writer) testsAbsence(x ast.Expr) (ast.Expr, bool) {
	switch v := ast.Unparen(x).(type) {
	case *ast.UnaryExpr:
		return v.X, v.Op == token.NOT
	case *ast.BinaryExpr:
		return v.X, v.Op == token.EQL
	}
	return x, false
}

func (e *writer) startsCursor(s *ast.AssignStmt) string {
	if s.Tok != token.DEFINE || len(s.Lhs) != 1 || len(s.Rhs) != 1 {
		return ""
	}
	to, _ := e.object(s.Lhs[0]).(*types.Var)
	from := e.cursors[to]
	if from == nil || !e.lentPointer(to.Type()) {
		return ""
	}
	moves := ""
	if slices.ContainsFunc(e.reader.uses[to], func(id *ast.Ident) bool { return e.movesCursor(id) }) {
		moves = "mut "
	}
	value := e.name(from)
	after := slices.ContainsFunc(e.reader.uses[from], func(id *ast.Ident) bool { return id.Pos() > s.End() })
	switch {
	case !e.borrowing[from]:
		value = e.reference(to) + value
	case e.mutable[to] && after:
		value = "&mut *" + value
	case !e.mutable[to] && e.mutable[from]:
		value = "&*" + value
	}
	return "let " + moves + e.name(to) + " = " + value + ";\n"
}

func (e *writer) changesInOrder(loop *ast.RangeStmt, n ast.Node) bool {
	k := e.lookups[loop]
	if k == nil || !e.mutable[k.item] || !slices.ContainsFunc(e.writes(n), func(x ast.Expr) bool {
		root, _ := e.rootOf(x)
		return root == types.Object(k.item)
	}) {
		return false
	}
	for inner := range ast.Preorder(n) {
		id, ok := inner.(*ast.Ident)
		if !ok {
			continue
		}
		v, ok := e.TypesInfo.Uses[id].(*types.Var)
		if ok && !v.IsField() && v != k.item && v.Pos() < loop.Pos() && e.changesPart(loop.Body, v) {
			return true
		}
	}
	return false
}

func (e *writer) changesOnly(loop *ast.RangeStmt, n ast.Node) bool {
	k := e.lookups[loop]
	if k == nil {
		return false
	}
	mine := func(x ast.Expr) bool {
		root, way := e.rootOf(x)
		return root == types.Object(k.item) && !slices.Contains(way, nil)
	}
	switch v := n.(type) {
	case *ast.AssignStmt:
		return !slices.ContainsFunc(v.Lhs, func(x ast.Expr) bool { return !mine(x) })
	case *ast.IncDecStmt:
		return mine(v.X)
	case *ast.CallExpr:
		fn := e.callee(v)
		d := e.bodies[fn]
		if d == nil || slices.ContainsFunc(e.lentTo(v), func(one lentPlace) bool { return !mine(one.place) }) {
			return false
		}
		for n := range ast.Preorder(d.Body) {
			if c, ok := n.(*ast.CallExpr); ok && e.builtin(c) != "len" && e.builtin(c) != "append" {
				return false
			}
			if id, ok := n.(*ast.Ident); ok {
				if v, ok := e.TypesInfo.ObjectOf(id).(*types.Var); ok && !v.IsField() && v.Parent() == v.Pkg().Scope() {
					return false
				}
			}
		}
		return true
	}
	return false
}
