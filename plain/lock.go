package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"

	"golang.org/x/tools/go/packages"
)

type locking struct {
	beside  map[*types.Var]*types.Var
	broken  map[*types.Var]bool
	taken   map[ast.Stmt]*lockTaken
	through map[*ast.SelectorExpr]*lockTaken
	covered map[ast.Node]bool
}

type lockTaken struct {
	owner   *ast.Ident
	value   *types.Var
	changed bool
	whole   bool
}

type locker struct {
	*locking
	info    *types.Info
	parents map[ast.Node]ast.Node
	locks   map[*types.Func][]*types.Var
	names   map[*types.Func][]*types.Func
	held    map[*types.Func]map[*types.Func]bool
}

func isMutex(t types.Type) bool {
	n, ok := types.Unalias(t).(*types.Named)
	return ok && n.Obj().Pkg() != nil && n.Obj().Pkg().Path() == "sync" && n.Obj().Name() == "Mutex"
}

func lockedValue(t types.Type) (mutex, value *types.Var) {
	if t == nil {
		return nil, nil
	}
	record, ok := declaredType(t).Underlying().(*types.Struct)
	if !ok || record.NumFields() != 2 {
		return nil, nil
	}
	a, b := record.Field(0), record.Field(1)
	if isMutex(b.Type()) {
		a, b = b, a
	}
	if !isMutex(a.Type()) || isMutex(b.Type()) || a.Name() == "_" || b.Name() == "_" || b.Embedded() {
		return nil, nil
	}
	return a, b
}

func planLocks(pkgs []*packages.Package) *locking {
	plan := &locking{beside: map[*types.Var]*types.Var{}, broken: map[*types.Var]bool{}, taken: map[ast.Stmt]*lockTaken{}, through: map[*ast.SelectorExpr]*lockTaken{}, covered: map[ast.Node]bool{}}
	l := &locker{locking: plan, locks: map[*types.Func][]*types.Var{}, names: map[*types.Func][]*types.Func{}, held: map[*types.Func]map[*types.Func]bool{}}
	for _, p := range pkgs {
		for _, name := range p.Types.Scope().Names() {
			if obj, ok := p.Types.Scope().Lookup(name).(*types.TypeName); ok && !obj.IsAlias() {
				if mutex, value := lockedValue(obj.Type()); mutex != nil {
					plan.beside[value] = mutex
				}
			}
		}
	}
	if len(plan.beside) == 0 {
		return plan
	}
	for _, p := range pkgs {
		l.info, l.parents = p.TypesInfo, map[ast.Node]ast.Node{}
		for _, f := range p.Syntax {
			l.parentsOf(f)
			for _, d := range f.Decls {
				if fn, ok := d.(*ast.FuncDecl); ok && fn.Body != nil {
					l.function(fn)
				}
			}
		}
		for _, f := range p.Syntax {
			for n := range ast.Preorder(f) {
				l.checkUse(n)
			}
		}
	}
	l.checkCalls()
	return plan
}

func (l *locker) parentsOf(f *ast.File) {
	var way []ast.Node
	ast.Inspect(f, func(n ast.Node) bool {
		if n == nil {
			way = way[:len(way)-1]
			return true
		}
		if len(way) > 0 {
			l.parents[n] = way[len(way)-1]
		}
		way = append(way, n)
		return true
	})
}

func (l *locker) call(x ast.Expr, method string) (*ast.Ident, *types.Var) {
	c, ok := ast.Unparen(x).(*ast.CallExpr)
	if !ok {
		return nil, nil
	}
	sel, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr)
	if !ok || sel.Sel.Name != method || l.info.Selections[sel] == nil || l.info.Selections[sel].Kind() != types.MethodVal {
		return nil, nil
	}
	owner := ast.Unparen(sel.X)
	if inner, ok := owner.(*ast.SelectorExpr); ok && isMutex(l.info.TypeOf(inner)) {
		owner = ast.Unparen(inner.X)
	}
	id, ok := owner.(*ast.Ident)
	if !ok {
		return nil, nil
	}
	v, ok := l.info.Uses[id].(*types.Var)
	if !ok || v.IsField() || v.Parent() == v.Pkg().Scope() {
		return nil, nil
	}
	t := v.Type()
	if p, ok := types.Unalias(t).(*types.Pointer); ok {
		t = p.Elem()
	}
	_, value := lockedValue(t)
	if value == nil || l.beside[value] == nil {
		return nil, nil
	}
	return id, value
}

func (l *locker) function(d *ast.FuncDecl) {
	fn := l.info.Defs[d.Name].(*types.Func)
	var at *lockTaken
	after := token.NoPos
	for i, s := range d.Body.List {
		start, ok := s.(*ast.ExprStmt)
		if !ok {
			continue
		}
		id, value := l.call(start.X, "Lock")
		if id == nil || i+1 == len(d.Body.List) {
			continue
		}
		end, ok := d.Body.List[i+1].(*ast.DeferStmt)
		if !ok {
			continue
		}
		if other, _ := l.call(end.Call, "Unlock"); other == nil || l.info.Uses[other] != l.info.Uses[id] || l.replaced(d.Body, l.info.Uses[id]) {
			continue
		}
		l.locks[fn] = append(l.locks[fn], value)
		if at != nil {
			l.broken[value] = true
			continue
		}
		at, after = &lockTaken{owner: id, value: value}, end.End()
		l.taken[start] = at
		l.covered[start], l.covered[end] = true, true
	}
	for n := range ast.Preorder(d.Body) {
		switch v := n.(type) {
		case *ast.SelectorExpr:
			id, ok := ast.Unparen(v.X).(*ast.Ident)
			if ok && at != nil && v.Pos() >= after && l.info.Uses[id] == l.info.Uses[at.owner] && declared(l.info.Uses[v.Sel]) == at.value && !l.leaves(v) {
				l.through[v] = at
				at.changed = at.changed || l.changes(v)
			}
		case *ast.Ident:
			if called, ok := declared(l.info.Uses[v]).(*types.Func); ok {
				l.names[fn] = append(l.names[fn], called)
				if at != nil && v.Pos() >= after {
					if l.held[fn] == nil {
						l.held[fn] = map[*types.Func]bool{}
					}
					l.held[fn][called] = true
				}
			}
		}
	}
	for v, taken := range l.through {
		if at != nil && taken == at && l.readsWhileChanging(v, at) {
			at.whole = true
		}
	}
}

func (l *locker) readsWhileChanging(x ast.Expr, at *lockTaken) bool {
	reads := func(all ...ast.Expr) bool {
		return slices.ContainsFunc(all, func(x ast.Expr) bool {
			for n := range ast.Preorder(x) {
				if sel, ok := n.(*ast.SelectorExpr); ok && l.through[sel] == at {
					return true
				}
			}
			return false
		})
	}
	found, entry := false, false
	for {
		switch p := l.parents[x].(type) {
		case *ast.ParenExpr:
			x = p
			continue
		case *ast.IndexExpr:
			if p.X != x {
				return false
			}
			found = found || reads(p.Index)
			_, entry = l.info.TypeOf(p.X).Underlying().(*types.Map)
			x = p
			continue
		case *ast.SelectorExpr:
			if method, ok := l.info.Selections[p].Obj().(*types.Func); ok {
				_, pointer := types.Unalias(method.Signature().Recv().Type()).(*types.Pointer)
				c, called := l.parents[p].(*ast.CallExpr)
				return pointer && (found || called && reads(c.Args...))
			}
			x, entry = p, false
			continue
		case *ast.AssignStmt:
			text := p.Tok != token.ASSIGN && is(l.info.TypeOf(x), types.IsString)
			return slices.Contains(p.Lhs, x) && (found || (entry || text) && reads(p.Rhs...))
		case *ast.IncDecStmt:
			return found
		case *ast.CallExpr:
			id, ok := ast.Unparen(p.Fun).(*ast.Ident)
			return ok && (id.Name == "append" || id.Name == "delete") && p.Args[0] == x && (found || reads(p.Args[1:]...))
		}
		return false
	}
}

func (l *locker) replaced(body ast.Node, v types.Object) bool {
	for n := range ast.Preorder(body) {
		switch s := n.(type) {
		case *ast.AssignStmt:
			if slices.ContainsFunc(s.Lhs, func(x ast.Expr) bool {
				id, ok := ast.Unparen(x).(*ast.Ident)
				return ok && l.info.Uses[id] == v
			}) {
				return true
			}
		case *ast.UnaryExpr:
			if id, ok := ast.Unparen(s.X).(*ast.Ident); ok && s.Op == token.AND && l.info.Uses[id] == v {
				return true
			}
		}
	}
	return false
}

func (l *locker) leaves(x ast.Expr) bool {
	for n := l.parents[x]; n != nil; n = l.parents[n] {
		switch v := n.(type) {
		case *ast.FuncLit, *ast.DeferStmt:
			return true
		case *ast.UnaryExpr:
			if v.Op == token.AND {
				return true
			}
		}
	}
	return false
}

func (l *locker) changes(x ast.Expr) bool {
	for {
		switch p := l.parents[x].(type) {
		case *ast.ParenExpr:
			x = p
			continue
		case *ast.IndexExpr:
			if p.X == x {
				x = p
				continue
			}
		case *ast.SelectorExpr:
			pick := l.info.Selections[p]
			if method, ok := pick.Obj().(*types.Func); ok {
				_, pointer := types.Unalias(method.Signature().Recv().Type()).(*types.Pointer)
				return pointer
			}
			x = p
			continue
		case *ast.AssignStmt:
			return slices.Contains(p.Lhs, x)
		case *ast.IncDecStmt:
			return true
		case *ast.CallExpr:
			id, ok := ast.Unparen(p.Fun).(*ast.Ident)
			return ok && id.Name == "delete" && p.Args[0] == x
		}
		return false
	}
}

func (l *locker) checkUse(n ast.Node) {
	switch v := n.(type) {
	case *ast.Field:
		if len(v.Names) < 2 && isMutex(l.info.TypeOf(v.Type)) {
			if _, record := l.parents[l.parents[v]].(*ast.StructType); record {
				l.covered[v] = true
			}
		}
	case *ast.CompositeLit:
		mutex, value := lockedValue(l.info.TypeOf(v))
		if value == nil || l.beside[value] == nil {
			return
		}
		for i, x := range v.Elts {
			pair, keyed := x.(*ast.KeyValueExpr)
			at := x
			if keyed {
				if declared(l.info.Uses[pair.Key.(*ast.Ident)]) != mutex {
					l.covered[pair.Key] = true
					continue
				}
				at = pair.Value
			} else if declaredType(l.info.TypeOf(v)).Underlying().(*types.Struct).Field(i) != mutex {
				continue
			}
			if made, ok := ast.Unparen(at).(*ast.CompositeLit); ok && len(made.Elts) == 0 {
				l.covered[x] = true
			} else {
				l.broken[value] = true
			}
		}
	case *ast.AssignStmt:
		for _, x := range v.Lhs {
			if _, value := lockedValue(l.info.TypeOf(x)); value != nil && setsOld(l.info, v, x) {
				l.broken[value] = true
			}
		}
	case *ast.Ident:
		used, ok := declared(l.info.Uses[v]).(*types.Var)
		if !ok || !used.IsField() {
			return
		}
		for value, mutex := range l.beside {
			if used != value && used != mutex || l.inside(v) {
				continue
			}
			if sel, ok := l.parents[v].(*ast.SelectorExpr); !ok || l.through[sel] == nil {
				l.broken[value] = true
			}
		}
	case *ast.SelectorExpr:
		pick := l.info.Selections[v]
		if pick == nil || l.inside(v) {
			return
		}
		if method, ok := pick.Obj().(*types.Func); ok && method.Signature().Recv() != nil && method.Pkg() != nil && method.Pkg().Path() == "sync" {
			for value, mutex := range l.beside {
				if mutex.Embedded() && l.holdsField(pick.Recv(), mutex) {
					l.broken[value] = true
				}
			}
		}
	}
}

func (l *locker) inside(n ast.Node) bool {
	for ; n != nil; n = l.parents[n] {
		if l.covered[n] {
			return true
		}
	}
	return false
}

func (l *locker) holdsField(t types.Type, field *types.Var) bool {
	if p, ok := types.Unalias(t).(*types.Pointer); ok {
		t = p.Elem()
	}
	mutex, _ := lockedValue(t)
	return mutex == field
}

func (l *locker) checkCalls() {
	for fn, calls := range l.held {
		seen := map[*types.Func]bool{}
		var reach func(*types.Func)
		reach = func(to *types.Func) {
			if seen[to] {
				return
			}
			seen[to] = true
			for _, value := range l.locks[to] {
				if slices.Contains(l.locks[fn], value) {
					l.broken[value] = true
				}
			}
			for _, next := range l.names[to] {
				reach(next)
			}
		}
		for to := range calls {
			reach(to)
		}
	}
}

func (l *locking) lockOf(t types.Type) *types.Var {
	mutex, value := lockedValue(t)
	if mutex == nil || l.beside[value] != mutex || l.broken[value] {
		return nil
	}
	return value
}

func (l *locking) lockedField(f types.Object) bool {
	v, ok := f.(*types.Var)
	return ok && v.IsField() && l.beside[v.Origin()] != nil && !l.broken[v.Origin()]
}

func (l *locking) guards(obj types.Object) bool {
	switch v := obj.(type) {
	case *types.Var:
		if l.lockedField(v) {
			return true
		}
		for value, mutex := range l.beside {
			if mutex == v.Origin() && !l.broken[value] {
				return true
			}
		}
	case *types.Func:
		return v.Pkg() != nil && v.Pkg().Path() == "sync"
	}
	return false
}

func (j *judge) holdsLock(t types.Type) bool {
	if j.locks.lockOf(t) != nil {
		return true
	}
	record, ok := t.Underlying().(*types.Struct)
	if !ok {
		return false
	}
	for f := range record.Fields() {
		if j.holdsLock(f.Type()) {
			return true
		}
	}
	return false
}

func (e *writer) lockName(at *lockTaken) string {
	if name := e.lockNames[at]; name != "" {
		return name
	}
	name := e.name(at.value)
	if e.namesALocal(unmarked(name)) {
		name = "guard"
		if e.taken(name) {
			name = e.temp(name)
		}
	}
	e.lockNames[at] = name
	return name
}

func (e *writer) namesALocal(name string) bool {
	for n := range ast.Preorder(e.fn.Node) {
		id, ok := n.(*ast.Ident)
		if !ok || e.TypesInfo.ObjectOf(id) == nil {
			continue
		}
		obj := e.TypesInfo.ObjectOf(id)
		if v, ok := obj.(*types.Var); (!ok || !v.IsField()) && unmarked(e.name(obj)) == name {
			return true
		}
	}
	return false
}

func (e *writer) takeLock(at *lockTaken) string {
	change, taken := "", e.base(at.owner)+"."+e.name(at.value)+".lock().unwrap();\n"
	switch {
	case at.whole:
		taken = "&mut *" + taken
	case at.changed:
		change = surelyMut
	}
	return "let " + change + e.lockName(at) + " = " + taken
}

func (e *writer) locked(x ast.Expr) bool {
	sel, ok := ast.Unparen(x).(*ast.SelectorExpr)
	return ok && e.locks.through[sel] != nil && !e.readsWhole(e.typ(sel))
}

func (e *writer) readsLocked(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		if inner, ok := n.(ast.Expr); ok && e.locked(inner) {
			return true
		}
	}
	return false
}

func (e *writer) readsWhole(t types.Type) bool {
	_, basic := t.Underlying().(*types.Basic)
	return basic && !is(t, types.IsString)
}

func (e *writer) lockedPlace(at *lockTaken) string {
	if e.readsWhole(at.value.Type()) {
		return "(*" + e.lockName(at) + ")"
	}
	return e.lockName(at)
}

func (j *judge) locksAway(value *types.Var) bool {
	switch value.Type().Underlying().(type) {
	case *types.Basic, *types.Slice, *types.Struct:
		return j.textOf(value.Type()) == nil
	}
	return false
}
