package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"

	"golang.org/x/tools/go/packages"
	"golang.org/x/tools/go/types/typeutil"
)

type lending struct {
	borrowing, mutable, kept map[*types.Var]bool
	lent                     map[*types.Var]bool
	pointed                  map[*types.TypeParam]bool
	standing                 map[*types.Named]bool
	owning, fixed            map[*types.Func]bool
	whole                    typeutil.Map
	locks                    *locking
	ownedMaps
}

type lender struct {
	*lending
	local   map[*types.Package]bool
	info    map[*types.Package]*types.Info
	parents map[ast.Node]ast.Node
	uses    map[*types.Var][]*ast.Ident
	returns map[*types.Func][]*ast.ReturnStmt
	starts  map[*types.Var]ast.Expr
	within  map[*ast.ReturnStmt]*types.Func
}

type reach struct {
	place                           ast.Expr
	part, promoted, address, called bool
	lost, pointer, inner, locked    bool
	method                          *types.Func
	to                              *types.Var
	slot                            *ast.IndexExpr
	pkg                             *types.Package
}

type pointerUse struct {
	fine, writes, returned, inner, given bool
	to                                   *types.Var
}

func planLending(pkgs []*packages.Package) *lender {
	l := &lender{
		lending: &lending{borrowing: map[*types.Var]bool{}, mutable: map[*types.Var]bool{}, kept: map[*types.Var]bool{}, owning: map[*types.Func]bool{}, pointed: map[*types.TypeParam]bool{}, standing: map[*types.Named]bool{}, locks: planLocks(pkgs)},
		local:   map[*types.Package]bool{}, info: map[*types.Package]*types.Info{}, parents: map[ast.Node]ast.Node{},
		uses: map[*types.Var][]*ast.Ident{}, returns: map[*types.Func][]*ast.ReturnStmt{}, starts: map[*types.Var]ast.Expr{}, within: map[*ast.ReturnStmt]*types.Func{},
	}
	for _, p := range pkgs {
		l.local[p.Types], l.info[p.Types] = true, p.TypesInfo
	}
	for _, p := range pkgs {
		for _, f := range p.Syntax {
			l.read(p, f)
		}
	}
	l.planOwnedMaps(pkgs)
	l.settle()
	l.planRows()
	l.planPointed(pkgs)
	l.judgeTypes(pkgs)
	return l
}

func pointedRecord(t types.Type) *types.Named {
	if t == nil {
		return nil
	}
	p, ok := types.Unalias(t).(*types.Pointer)
	if !ok {
		return nil
	}
	n, _ := declaredType(p.Elem()).(*types.Named)
	return n
}

func pointedCollection(t types.Type) types.Type {
	if t == nil {
		return nil
	}
	p, ok := types.Unalias(t).(*types.Pointer)
	if !ok || !borrowedCollection(p.Elem()) {
		return nil
	}
	inner := p.Elem().Underlying().(interface{ Elem() types.Type }).Elem()
	if row := borrowedList(inner); row != nil {
		inner = row.Elem()
	}
	if !sharesNothing(inner) {
		return nil
	}
	return types.Unalias(p.Elem())
}

func (l *lending) lentPointer(t types.Type) bool {
	if n := pointedRecord(t); n != nil {
		return l.whole.At(n) != nil
	}
	return l.lentCollection(t)
}

func (l *lending) lentCollection(t types.Type) bool {
	c := pointedCollection(t)
	return c != nil && l.whole.At(c) != nil
}

func (l *lender) recordPointer(t types.Type) bool {
	n := pointedRecord(t)
	if n == nil || !l.local[n.Obj().Pkg()] || n.Obj().Parent() != n.Obj().Pkg().Scope() {
		return false
	}
	_, ok := n.Underlying().(*types.Struct)
	return ok
}

func (l *lender) read(p *packages.Package, f *ast.File) {
	var stack []ast.Node
	ast.Inspect(f, func(n ast.Node) bool {
		if n == nil {
			stack = stack[:len(stack)-1]
			return true
		}
		if len(stack) > 0 {
			l.parents[n] = stack[len(stack)-1]
		}
		stack = append(stack, n)
		return true
	})
	for n := range ast.Preorder(f) {
		switch v := n.(type) {
		case *ast.FuncDecl:
			fn := p.TypesInfo.Defs[v.Name].(*types.Func)
			sig := fn.Signature()
			if recv := sig.Recv(); recv != nil && l.recordPointer(recv.Type()) {
				l.borrowing[recv] = true
			}
			for param := range sig.Params().Variables() {
				if (l.recordPointer(param.Type()) || pointedParameter(param.Type()) != nil || pointedCollection(param.Type()) != nil) && !sig.Variadic() {
					l.borrowing[param] = true
				}
			}
			if v.Body == nil {
				continue
			}
			l.owning[fn] = sig.Results().Len() == 1 && l.recordPointer(sig.Results().At(0).Type()) && sig.Results().At(0).Name() == ""
			l.returns[fn] = nil
			ast.Inspect(v.Body, func(inner ast.Node) bool {
				if back, ok := inner.(*ast.ReturnStmt); ok {
					l.returns[fn] = append(l.returns[fn], back)
					l.within[back] = fn
				}
				_, literal := inner.(*ast.FuncLit)
				return !literal
			})
		case *ast.AssignStmt:
			if v.Tok != token.DEFINE || len(v.Lhs) != len(v.Rhs) {
				continue
			}
			for i, x := range v.Lhs {
				l.start(p.TypesInfo, x.(*ast.Ident), v.Rhs[i])
			}
		case *ast.ValueSpec:
			if len(v.Names) == len(v.Values) {
				for i, name := range v.Names {
					l.start(p.TypesInfo, name, v.Values[i])
				}
			}
		case *ast.Ident:
			if obj, ok := p.TypesInfo.Uses[v].(*types.Var); ok {
				l.uses[obj] = append(l.uses[obj], v)
			}
		}
	}
}

func (l *lender) start(info *types.Info, name *ast.Ident, value ast.Expr) {
	obj, ok := info.Defs[name].(*types.Var)
	if ok && namedRows(obj.Type()) {
		l.starts[obj] = value
	}
	if ok && l.recordPointer(obj.Type()) && obj.Parent() != obj.Pkg().Scope() {
		l.starts[obj] = value
		l.kept[obj] = true
	}
}

func (l *lender) settle() {
	for changed := true; changed; {
		changed = l.strike(l.borrowing, func(v *types.Var, id *ast.Ident) bool {
			use := l.use(v.Pkg(), id)
			return use.fine && !use.returned && !use.given && (use.to == nil || l.borrowing[use.to])
		})
		changed = l.strikeCursors() || changed
		for v := range l.kept {
			if !l.fresh(v.Pkg(), l.starts[v]) {
				delete(l.kept, v)
				changed = true
			}
		}
		changed = l.strike(l.kept, func(v *types.Var, id *ast.Ident) bool {
			use := l.use(v.Pkg(), id)
			return use.fine && !use.inner && (!use.returned || l.returnsWhole(id)) && (use.to == nil || l.borrowing[use.to])
		}) || changed
		for fn, owns := range l.owning {
			if !owns {
				continue
			}
			for _, back := range l.returns[fn] {
				if len(back.Results) != 1 || !l.handsOver(fn.Pkg(), back.Results[0]) {
					l.owning[fn] = false
					changed = true
					break
				}
			}
		}
	}
	for changed := true; changed; {
		changed = false
		for v, ids := range l.uses {
			if l.mutable[v] || !l.borrowing[v] && !l.kept[v] {
				continue
			}
			for _, id := range ids {
				if use := l.use(v.Pkg(), id); use.writes || use.to != nil && l.mutable[use.to] {
					l.mutable[v], changed = true, true
					break
				}
			}
		}
	}
}

func (l *lender) strike(from map[*types.Var]bool, stays func(*types.Var, *ast.Ident) bool) bool {
	changed := false
	for v := range from {
		if slices.ContainsFunc(l.uses[v], func(id *ast.Ident) bool { return !stays(v, id) }) {
			delete(from, v)
			changed = true
		}
	}
	return changed
}

func (l *lender) follow(pkg *types.Package, x ast.Expr) reach {
	info := l.info[pkg]
	r := reach{pkg: pkg}
	for {
		r.place = l.reachedAs(x)
		if at := l.slot(info, x); at != nil && r.part {
			switch p := l.parents[r.place].(type) {
			case *ast.SelectorExpr:
			case *ast.StarExpr:
				x = p
				continue
			default:
				r.slot = at
				return r
			}
		} else if _, pointer := info.TypeOf(x).Underlying().(*types.Pointer); pointer && r.part {
			r.pointer = true
			return r
		}
		switch p := l.parents[r.place].(type) {
		case *ast.SelectorExpr:
			pick := info.Selections[p]
			if pick == nil {
				r.lost = true
				return r
			}
			if l.locks.guards(pick.Obj()) {
				r.locked = true
				return r
			}
			r.promoted = r.promoted || len(pick.Index()) != 1
			if method, ok := declared(pick.Obj()).(*types.Func); ok {
				r.method, r.called = method, pick.Kind() == types.MethodVal && l.isCalled(p)
				return r
			}
			x, r.part = p, true
			continue
		case *ast.IndexExpr:
			if p.X == r.place {
				x, r.part = p, true
				continue
			}
		case *ast.UnaryExpr:
			if p.Op == token.AND {
				r.address, r.to = true, l.argument(pkg, p)
				r.inner = r.part && r.to == nil && l.recordPointer(info.TypeOf(p))
			}
		case *ast.CallExpr:
			r.to = l.argument(pkg, r.place)
		}
		return r
	}
}

func (l *lender) outer(x ast.Expr) ast.Expr {
	for {
		bracket, ok := l.parents[x].(*ast.ParenExpr)
		if !ok {
			return x
		}
		x = bracket
	}
}

func (l *lender) reachedAs(x ast.Expr) ast.Expr {
	x = l.outer(x)
	if address, ok := l.parents[x].(*ast.UnaryExpr); ok && address.Op == token.AND {
		if _, picked := l.parents[l.outer(address)].(*ast.SelectorExpr); picked {
			return l.outer(address)
		}
	}
	return x
}

func (l *lender) returnsWhole(x ast.Expr) bool {
	back, ok := l.parents[l.outer(x)].(*ast.ReturnStmt)
	return ok && l.owning[l.within[back]]
}

func (l *lender) judgeTypes(pkgs []*packages.Package) {
	var shared typeutil.Map
	see := func(t types.Type, fine bool, at ast.Node) {
		to := pointedCollection(t)
		if l.recordPointer(t) {
			to = pointedRecord(t)
		}
		if to != nil {
			l.whole.Set(to, true)
			if !fine {
				shared.Set(to, true)
				if n, ok := to.(*types.Named); ok && l.mapped[n] {
					l.elsewhere[n] = append(l.elsewhere[n], at)
				}
			}
			return
		}
		for _, n := range l.inside(t) {
			shared.Set(n, true)
		}
	}
	for _, p := range pkgs {
		for id, obj := range p.TypesInfo.Defs {
			switch v := obj.(type) {
			case *types.Var:
				see(v.Type(), l.borrowing[v] || l.kept[v] || l.mapped[pointedRecord(v.Type())] && v.Name() == "_", id)
			case *types.Func:
				for result := range v.Signature().Results().Variables() {
					see(result.Type(), l.owning[v], id)
				}
			case *types.TypeName:
				if v.IsAlias() {
					see(v.Type(), false, id)
				} else {
					see(v.Type().Underlying(), false, id)
				}
			}
		}
		for _, f := range p.Syntax {
			for n := range ast.Preorder(f) {
				v, ok := n.(*ast.SwitchStmt)
				if !ok {
					continue
				}
				for _, test := range caseTests(v) {
					if place := besideNil(p.TypesInfo, test); place != nil {
						see(p.TypesInfo.TypeOf(place), false, place)
					}
				}
			}
		}
		for x, tv := range p.TypesInfo.Types {
			if tv.IsNil() {
				if to := l.argument(p.Types, x); to != nil {
					see(to.Type(), false, x)
				}
				continue
			}
			if test, ok := x.(*ast.BinaryExpr); ok {
				if place := besideNil(p.TypesInfo, test); place != nil && !l.knowsNil(p.TypesInfo, place) {
					see(p.TypesInfo.TypeOf(place), false, place)
				}
			}
			if tv.IsType() {
				see(tv.Type, l.plainMention(x), x)
			} else {
				see(tv.Type, l.covered(p.Types, x), x)
			}
		}
	}
	for n := range l.standing {
		shared.Set(n, true)
	}
	shared.Iterate(func(t types.Type, _ any) { l.whole.Delete(t) })
}

func (l *lender) inside(t types.Type) []types.Type {
	switch v := types.Unalias(t).(type) {
	case *types.Pointer:
		if l.recordPointer(v) {
			return []types.Type{pointedRecord(v)}
		}
		if to := pointedCollection(v); to != nil {
			return []types.Type{to}
		}
		return l.inside(v.Elem())
	case *types.Slice:
		return l.inside(v.Elem())
	case *types.Array:
		return l.inside(v.Elem())
	case *types.Chan:
		return l.inside(v.Elem())
	case *types.Map:
		if n := l.mapRecord(v); l.mapped[n] {
			l.whole.Set(n, true)
			return l.inside(v.Key())
		}
		return append(l.inside(v.Key()), l.inside(v.Elem())...)
	case *types.Named:
		var all []types.Type
		for arg := range v.TypeArgs().Types() {
			all = append(all, l.inside(arg)...)
		}
		return all
	}
	return nil
}

func (l *lender) plainMention(x ast.Expr) bool {
	switch p := l.parents[x].(type) {
	case *ast.ValueSpec:
		return true
	case *ast.MapType:
		return p.Value == x
	case *ast.Field:
		list, ok := l.parents[p].(*ast.FieldList)
		if !ok {
			return false
		}
		switch at := l.parents[list].(type) {
		case *ast.FuncDecl:
			return true
		case *ast.FuncType:
			_, declared := l.parents[at].(*ast.FuncDecl)
			return declared
		}
	}
	return false
}

func (l *lender) covered(pkg *types.Package, x ast.Expr) bool {
	switch v := x.(type) {
	case *ast.ParenExpr:
		return l.covered(pkg, v.X)
	case *ast.Ident:
		obj, _ := l.info[pkg].ObjectOf(v).(*types.Var)
		return l.borrowing[obj] || l.kept[obj]
	case *ast.IndexExpr:
		return l.slot(l.info[pkg], v) != nil && l.slotCovered(pkg, v)
	case *ast.CompositeLit:
		return l.inMapLiteral(pkg, v)
	case *ast.CallExpr:
		return l.owning[l.called(pkg, v)]
	case *ast.UnaryExpr:
		if _, literal := ast.Unparen(v.X).(*ast.CompositeLit); literal {
			if _, starts := l.startOf(pkg, v); starts || l.ownedAtOnce(pkg, v) {
				return true
			}
		}
		if to := l.argument(pkg, v); to != nil {
			return l.borrowing[to]
		}
		if sel, ok := l.parents[l.outer(v)].(*ast.SelectorExpr); ok {
			use := l.reach(l.follow(pkg, sel.X))
			return use.fine && !use.inner && (use.to == nil || l.borrowing[use.to])
		}
		return l.returnsWhole(v)
	}
	return false
}

func (l *lender) startOf(pkg *types.Package, x ast.Expr) (*types.Var, bool) {
	x = l.outer(x)
	var names, values []ast.Expr
	switch p := l.parents[x].(type) {
	case *ast.AssignStmt:
		names, values = p.Lhs, p.Rhs
	case *ast.ValueSpec:
		names, values = identsOf(p.Names), p.Values
	}
	for i, value := range values {
		if value == x && i < len(names) {
			if id, ok := names[i].(*ast.Ident); ok {
				obj, _ := l.info[pkg].Defs[id].(*types.Var)
				return obj, l.kept[obj]
			}
		}
	}
	return nil, false
}

func (l *lender) fresh(pkg *types.Package, x ast.Expr) bool {
	switch v := ast.Unparen(x).(type) {
	case *ast.CompositeLit:
		return v.Type == nil && l.inMapLiteral(pkg, v)
	case *ast.UnaryExpr:
		_, literal := ast.Unparen(v.X).(*ast.CompositeLit)
		return v.Op == token.AND && literal
	case *ast.CallExpr:
		return l.owning[l.called(pkg, v)]
	}
	return false
}

func (l *lender) handsOver(pkg *types.Package, x ast.Expr) bool {
	if l.fresh(pkg, x) {
		return true
	}
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		obj, _ := l.info[pkg].Uses[v].(*types.Var)
		return l.kept[obj]
	case *ast.UnaryExpr:
		id, ok := ast.Unparen(v.X).(*ast.Ident)
		if v.Op != token.AND || !ok {
			return false
		}
		obj, ok := l.info[pkg].Uses[id].(*types.Var)
		return ok && obj.Parent() != pkg.Scope() && l.onlyLent(pkg, obj)
	}
	return false
}

func (l *lender) onlyLent(pkg *types.Package, obj *types.Var) bool {
	for _, id := range l.uses[obj] {
		var at ast.Expr = id
		for {
			at = l.reachedAs(at)
			sel, ok := l.parents[at].(*ast.SelectorExpr)
			if !ok || l.info[pkg].Selections[sel] == nil {
				break
			}
			if method, ok := declared(l.info[pkg].Selections[sel].Obj()).(*types.Func); ok {
				recv := method.Signature().Recv()
				if _, pointer := recv.Type().(*types.Pointer); pointer && !l.borrowing[recv] || !l.isCalled(sel) {
					return false
				}
				break
			}
			at = sel
		}
		address, ok := l.parents[at].(*ast.UnaryExpr)
		if !ok || address.Op != token.AND {
			continue
		}
		if _, back := l.parents[l.outer(address)].(*ast.ReturnStmt); back && at == l.outer(id) {
			continue
		}
		if to := l.argument(pkg, address); to == nil || !l.borrowing[to] {
			return false
		}
	}
	return true
}

func (l *lender) called(pkg *types.Package, c *ast.CallExpr) *types.Func {
	switch f := calledName(c).(type) {
	case *ast.Ident:
		fn, _ := declared(l.info[pkg].Uses[f]).(*types.Func)
		return fn
	case *ast.SelectorExpr:
		fn, _ := declared(l.info[pkg].Uses[f.Sel]).(*types.Func)
		return fn
	}
	return nil
}

func (l *lender) isCalled(x ast.Expr) bool {
	x = l.outer(x)
	c, ok := l.parents[x].(*ast.CallExpr)
	return ok && c.Fun == x
}

func (l *lender) argument(pkg *types.Package, x ast.Expr) *types.Var {
	x = l.outer(x)
	c, ok := l.parents[x].(*ast.CallExpr)
	if !ok {
		return nil
	}
	fn := l.called(pkg, c)
	if fn == nil || !l.local[fn.Pkg()] {
		return nil
	}
	return parameterOf(l.info[pkg], fn, c, x)
}

func parameterOf(info *types.Info, fn *types.Func, c *ast.CallExpr, x ast.Expr) *types.Var {
	i := slices.Index(c.Args, x)
	if i < 0 {
		return nil
	}
	if s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok {
		if pick := info.Selections[s]; pick != nil && pick.Kind() == types.MethodExpr {
			if i--; i < 0 {
				return fn.Signature().Recv()
			}
		}
	}
	if i >= fn.Signature().Params().Len() {
		return nil
	}
	return fn.Signature().Params().At(i)
}

func (l *lender) use(pkg *types.Package, id *ast.Ident) pointerUse {
	switch p := l.parents[l.outer(id)].(type) {
	case *ast.ReturnStmt:
		return pointerUse{fine: true, returned: true}
	case *ast.CallExpr:
		to := l.argument(pkg, id)
		return pointerUse{fine: to != nil, to: to}
	case *ast.StarExpr:
		return l.reach(l.follow(pkg, p))
	case *ast.SelectorExpr:
		return l.reach(l.follow(pkg, id))
	case *ast.BinaryExpr:
		return pointerUse{fine: besideNil(l.info[pkg], p) != nil}
	case *ast.AssignStmt:
		return l.handedOn(pkg, id, p)
	}
	return pointerUse{}
}

func besideNil(info *types.Info, test *ast.BinaryExpr) ast.Expr {
	switch {
	case info.Types[test.X].IsNil():
		return test.Y
	case info.Types[test.Y].IsNil():
		return test.X
	}
	return nil
}

func (l *lender) reach(r reach) pointerUse {
	switch {
	case r.locked:
		return pointerUse{fine: true}
	case r.lost || r.promoted:
		return pointerUse{}
	case r.slot != nil:
		return l.slotUse(r.pkg, r.slot)
	case r.pointer:
		return pointerUse{fine: !l.written(r.place)}
	case r.method != nil:
		recv := r.method.Signature().Recv()
		if _, pointer := recv.Type().(*types.Pointer); !pointer {
			recv = nil
		}
		return pointerUse{fine: r.called && l.local[r.method.Pkg()], to: recv}
	case r.address:
		return pointerUse{fine: r.to != nil || r.inner, to: r.to, inner: r.inner}
	}
	return pointerUse{fine: true, writes: l.written(r.place) || deletesFrom(l.info[r.pkg], l.parents[r.place], r.place) || l.goesThroughMutably(r.place)}
}

func deletesFrom(info *types.Info, parent ast.Node, x ast.Expr) bool {
	c, ok := parent.(*ast.CallExpr)
	return ok && builtinName(info, c) == "delete" && c.Args[0] == x
}

func (l *lender) written(x ast.Expr) bool {
	switch p := l.parents[x].(type) {
	case *ast.AssignStmt:
		for _, to := range p.Lhs {
			if to == x {
				return true
			}
		}
	case *ast.IncDecStmt:
		return true
	case *ast.RangeStmt:
		return p.Key == x || p.Value == x
	}
	return false
}
