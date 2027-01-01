package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"

	"golang.org/x/tools/go/packages"
)

type origins struct {
	made, held, inside, unknown bool
}

type sharing struct {
	lends   *lending
	group   map[*types.Var]*types.Var
	from    map[*types.Var]origins
	next    map[*types.Var][]*types.Var
	absent  map[*types.Var]bool
	holders map[*types.Var]bool
	cells   map[*types.Var]bool
	looping map[*types.Var]bool
	goal    map[ast.Expr]*types.Var
	callers map[*types.Var]bool
	handed  map[ast.Expr]bool
	leads   []lead

	leadsInto map[*types.Var]sources
}

type sharer struct {
	*lender
	*sharing
	info *types.Info
}

type pointerForm int

const (
	unsettled pointerForm = iota
	lentForm
	borrowedForm
	countedForm
)

func (l *lender) planSharing(pkgs []*packages.Package) *sharing {
	plan := &sharing{lends: l.lending, group: map[*types.Var]*types.Var{}, from: map[*types.Var]origins{}, next: map[*types.Var][]*types.Var{}, absent: map[*types.Var]bool{}, holders: map[*types.Var]bool{}, cells: map[*types.Var]bool{}, looping: map[*types.Var]bool{}, goal: map[ast.Expr]*types.Var{}, callers: map[*types.Var]bool{}, handed: map[ast.Expr]bool{}}
	for _, p := range pkgs {
		s := &sharer{l, plan, p.TypesInfo}
		s.firstLinks()
		for _, f := range p.Syntax {
			for n := range ast.Preorder(f) {
				s.flows(n)
			}
		}
	}
	plan.spreadAbsence()
	l.traceLeads(plan)
	for _, p := range pkgs {
		s := &sharer{l, plan, p.TypesInfo}
		for _, f := range p.Syntax {
			for n := range ast.Preorder(f) {
				s.writes(n)
			}
		}
	}
	return plan
}

func (s *sharer) firstLinks() {
	for _, obj := range s.info.Defs {
		name, ok := obj.(*types.TypeName)
		if !ok {
			continue
		}
		record, ok := name.Type().Underlying().(*types.Struct)
		if !ok {
			continue
		}
		for f := range record.Fields() {
			if s.points(f.Type()) && pointedRecord(f.Type()) == declaredType(name.Type()) {
				s.absent[f.Origin()] = true
			}
		}
	}
}

func (s *sharing) root(v *types.Var) *types.Var {
	for s.group[v] != nil {
		v = s.group[v]
	}
	return v
}

func (s *sharing) add(to *types.Var, more origins) {
	to = s.root(to)
	all := s.from[to]
	s.from[to] = origins{all.made || more.made, all.held || more.held, all.inside || more.inside, all.unknown || more.unknown}
}

func (s *sharing) spreadAbsence() {
	var queue []*types.Var
	for v := range s.absent {
		queue = append(queue, v)
	}
	for len(queue) > 0 {
		v := queue[0]
		queue = queue[1:]
		for _, to := range s.next[v] {
			if !s.absent[to] && !s.callers[to] {
				s.absent[to] = true
				queue = append(queue, to)
			}
		}
	}
}

func (s *sharer) points(t types.Type) bool {
	p, ok := types.Unalias(t).(*types.Pointer)
	if !ok {
		return false
	}
	if _, open := types.Unalias(p.Elem()).(*types.TypeParam); open {
		return true
	}
	return s.recordPointer(p) && !s.lentPointer(p)
}

func (s *sharer) holdsPointers(t types.Type) bool {
	if list := borrowedList(t); list != nil {
		return s.points(list.Elem())
	}
	return s.points(t)
}

func (s *sharing) form(v *types.Var) pointerForm {
	if s.lends.borrowing[v] {
		return lentForm
	}
	from := s.from[s.root(v)]
	switch {
	case from.unknown || from.inside && (from.made || from.held):
		return unsettled
	case from.inside && (v.IsField() || v.Parent() == v.Pkg().Scope()):
		return unsettled
	case from.inside:
		return borrowedForm
	}
	return countedForm
}

func (s *sharer) join(from, to *types.Var) {
	s.next[from] = append(s.next[from], to)
	if s.borrowing[to] {
		return
	}
	if s.borrowing[from] {
		s.add(to, origins{unknown: true})
		return
	}
	a, b := s.root(from), s.root(to)
	if a == b {
		return
	}
	s.group[a] = b
	s.add(b, s.from[a])
}

func listsPointers(t types.Type) bool {
	switch t.Underlying().(type) {
	case *types.Slice, *types.Array, *types.Map:
		return true
	}
	return false
}

func (s *sharer) place(x ast.Expr) *types.Var {
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		obj, _ := s.info.ObjectOf(v).(*types.Var)
		return obj
	case *ast.SelectorExpr:
		obj, _ := s.info.Uses[v.Sel].(*types.Var)
		if obj != nil {
			return obj.Origin()
		}
	case *ast.IndexExpr:
		if borrowedList(s.info.TypeOf(v.X)) != nil {
			return s.place(v.X)
		}
	case *ast.SliceExpr:
		return s.place(v.X)
	}
	return nil
}

func (s *sharer) flow(x ast.Expr, to *types.Var) {
	if to == nil || !s.holdsPointers(to.Type()) {
		return
	}
	x = ast.Unparen(x)
	s.goal[x] = to
	s.leads = append(s.leads, lead{s.info, x, 0, to})
	if s.info.Types[x].IsNil() {
		s.absent[to] = s.absent[to] || s.points(to.Type()) || s.points(s.info.TypeOf(x))
		return
	}
	if from := s.place(x); from != nil {
		s.join(from, to)
		if listsPointers(s.info.TypeOf(x)) {
			s.next[to] = append(s.next[to], from)
		}
		return
	}
	switch v := x.(type) {
	case *ast.UnaryExpr:
		if v.Op == token.AND {
			s.address(ast.Unparen(v.X), to)
			return
		}
	case *ast.CompositeLit:
		s.elements(v, to)
		return
	case *ast.CallExpr:
		if s.result(v, to) {
			return
		}
	}
	s.add(to, origins{unknown: true})
}

func (s *sharer) address(x ast.Expr, to *types.Var) {
	switch v := x.(type) {
	case *ast.CompositeLit:
		s.add(to, origins{made: true})
	case *ast.StarExpr:
		s.flow(v.X, to)
	case *ast.Ident:
		if obj, ok := s.info.Uses[v].(*types.Var); ok && obj.Parent() != obj.Pkg().Scope() && !s.borrowing[to] {
			if s.leavesWithReturn(v, obj) {
				s.handed[s.parents[s.outer(v)].(*ast.UnaryExpr)] = true
			} else {
				s.holders[obj] = true
			}
		}
		s.add(to, origins{held: true})
	case *ast.SelectorExpr, *ast.IndexExpr:
		s.add(to, origins{inside: true})
	default:
		s.add(to, origins{unknown: true})
	}
}

func (s *sharer) leavesWithReturn(id *ast.Ident, obj *types.Var) bool {
	address, ok := s.parents[s.outer(id)].(*ast.UnaryExpr)
	if !ok {
		return false
	}
	back, ok := s.parents[s.outer(address)].(*ast.ReturnStmt)
	return ok && s.within[back] != nil && !slices.ContainsFunc(s.lender.uses[obj], func(use *ast.Ident) bool {
		for n := s.parents[use]; n != nil; n = s.parents[n] {
			if _, kept := n.(*ast.FuncLit); kept || n == back && use != id {
				return true
			}
		}
		return false
	})
}

func (s *sharer) elements(list *ast.CompositeLit, to *types.Var) {
	if borrowedList(s.info.TypeOf(list)) == nil {
		s.add(to, origins{made: true})
		return
	}
	for _, x := range list.Elts {
		if pair, ok := x.(*ast.KeyValueExpr); ok {
			s.absent[to] = true
			x = pair.Value
		}
		s.flow(x, to)
	}
}

func (s *sharer) builtin(c *ast.CallExpr) string {
	id, ok := ast.Unparen(c.Fun).(*ast.Ident)
	if !ok {
		return ""
	}
	if _, ok := s.info.Uses[id].(*types.Builtin); !ok {
		return ""
	}
	return id.Name
}

func (s *sharer) result(c *ast.CallExpr, to *types.Var) bool {
	switch s.builtin(c) {
	case "append":
		s.flow(c.Args[0], to)
		for _, x := range c.Args[1:] {
			s.flow(x, to)
		}
		return true
	case "make":
		if n := s.info.Types[c.Args[1]].Value; n == nil || constant.Sign(n) != 0 {
			s.absent[to] = true
		}
		return true
	case "new":
		s.add(to, origins{made: true})
		return true
	}
	fn := s.declared(c)
	if fn == nil || fn.Signature().Results().Len() != 1 {
		return false
	}
	s.join(fn.Signature().Results().At(0), to)
	if listsPointers(s.info.TypeOf(c)) {
		s.next[to] = append(s.next[to], fn.Signature().Results().At(0))
	}
	return true
}

func (s *sharer) declared(c *ast.CallExpr) *types.Func {
	var id *ast.Ident
	switch v := calledName(c).(type) {
	case *ast.Ident:
		id = v
	case *ast.SelectorExpr:
		id = v.Sel
	default:
		return nil
	}
	fn, _ := s.info.Uses[id].(*types.Func)
	if fn == nil || !s.local[fn.Pkg()] {
		return nil
	}
	return fn.Origin()
}

func (s *sharer) flows(n ast.Node) {
	switch v := n.(type) {
	case *ast.AssignStmt:
		s.several(v.Lhs, v.Rhs)
	case *ast.ValueSpec:
		if len(v.Values) > 0 {
			s.several(identsOf(v.Names), v.Values)
			return
		}
		for _, name := range v.Names {
			s.zero(s.info.TypeOf(name), s.place(name))
		}
	case *ast.RangeStmt:
		if v.Value != nil {
			s.flow(v.X, s.place(v.Value))
		}
	case *ast.IndexExpr:
		if s.info.Types[v.X].Type == nil {
			return
		}
		if m, ok := s.info.TypeOf(v.X).Underlying().(*types.Map); ok {
			s.zero(m.Elem(), nil)
		}
	case *ast.CompositeLit:
		s.fields(v)
		s.gaps(v)
	case *ast.CallExpr:
		s.arguments(v)
	case *ast.ReturnStmt:
		s.returned(v)
	case *ast.BinaryExpr:
		s.tested(besideNil(s.info, v))
	case *ast.SwitchStmt:
		for _, test := range caseTests(v) {
			s.tested(besideNil(s.info, test))
		}
	case *ast.FuncDecl:
		fn, ok := s.info.Defs[v.Name].(*types.Func)
		if !ok {
			return
		}
		for result := range fn.Signature().Results().Variables() {
			if result.Name() != "" {
				s.zero(result.Type(), result)
			}
		}
	}
}

func (s *sharer) tested(x ast.Expr) {
	if x == nil || !s.points(s.info.TypeOf(x)) {
		return
	}
	at := s.place(x)
	if c, ok := ast.Unparen(x).(*ast.CallExpr); ok {
		if fn := s.declared(c); fn != nil && fn.Signature().Results().Len() == 1 {
			at = fn.Signature().Results().At(0)
		}
	}
	if at != nil {
		s.absent[at] = true
	}
}

func (s *sharer) several(names, values []ast.Expr) {
	if len(names) == len(values) {
		for i, x := range names {
			s.flow(values[i], s.place(x))
		}
		return
	}
	c, ok := ast.Unparen(values[0]).(*ast.CallExpr)
	var fn *types.Func
	if ok {
		fn = s.declared(c)
	}
	for i, x := range names {
		to := s.place(x)
		switch {
		case to == nil || !s.holdsPointers(to.Type()):
		case fn == nil || fn.Signature().Results().Len() != len(names):
			s.add(to, origins{unknown: true})
		default:
			s.join(fn.Signature().Results().At(i), to)
			s.next[to] = append(s.next[to], fn.Signature().Results().At(i))
			s.leads = append(s.leads, lead{s.info, c, i, to})
		}
	}
}

func (s *sharer) zero(t types.Type, at *types.Var) {
	if at != nil && s.points(t) {
		s.absent[at] = true
		return
	}
	switch v := t.Underlying().(type) {
	case *types.Array:
		s.zero(v.Elem(), nil)
	case *types.Struct:
		for f := range v.Fields() {
			s.zero(f.Type(), f.Origin())
		}
	}
}

func (s *sharer) gaps(list *ast.CompositeLit) {
	keyed := slices.ContainsFunc(list.Elts, func(x ast.Expr) bool { _, ok := x.(*ast.KeyValueExpr); return ok })
	switch v := s.info.TypeOf(list).Underlying().(type) {
	case *types.Slice:
		if keyed {
			s.zero(v.Elem(), nil)
		}
	case *types.Array:
		if keyed || int64(len(list.Elts)) < v.Len() {
			s.zero(v.Elem(), nil)
		}
	}
}

func (s *sharer) fields(record *ast.CompositeLit) {
	t, ok := s.info.TypeOf(record).Underlying().(*types.Struct)
	if p, pointer := s.info.TypeOf(record).Underlying().(*types.Pointer); pointer {
		t, ok = p.Elem().Underlying().(*types.Struct)
	}
	if !ok {
		return
	}
	given := map[*types.Var]bool{}
	for i, x := range record.Elts {
		f := t.Field(i)
		if pair, named := x.(*ast.KeyValueExpr); named {
			f, _ = s.info.Uses[pair.Key.(*ast.Ident)].(*types.Var)
			x = pair.Value
		}
		given[f.Origin()] = true
		s.flow(x, f.Origin())
	}
	for f := range t.Fields() {
		if !given[f.Origin()] {
			s.zero(f.Type(), f.Origin())
		}
	}
}

func (s *sharer) arguments(c *ast.CallExpr) {
	if s.builtin(c) == "make" {
		if list := borrowedList(s.info.TypeOf(c)); list != nil {
			s.zero(list.Elem(), nil)
		}
	}
	fn := s.declared(c)
	if fn == nil {
		return
	}
	sig := fn.Signature()
	if sel, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && sig.Recv() != nil && s.points(sig.Recv().Type()) {
		s.callers[sig.Recv()] = true
		switch pick := s.info.Selections[sel]; {
		case pick != nil && len(pick.Index()) > 1:
			if !s.borrowing[sig.Recv()] {
				s.add(sig.Recv(), origins{inside: true})
			}
		case s.points(s.info.TypeOf(sel.X)):
			s.flow(sel.X, sig.Recv())
		default:
			s.address(ast.Unparen(sel.X), sig.Recv())
		}
	}
	for i, x := range c.Args {
		switch last := sig.Params().Len() - 1; {
		case last < 0:
		case sig.Variadic() && i >= last:
			s.flow(x, sig.Params().At(last))
		case i <= last:
			s.flow(x, sig.Params().At(i))
		}
	}
}

func (s *sharer) returned(back *ast.ReturnStmt) {
	fn := s.within[back]
	if fn == nil {
		return
	}
	results := fn.Origin().Signature().Results()
	if len(back.Results) == results.Len() {
		for i, x := range back.Results {
			s.flow(x, results.At(i))
		}
		return
	}
	if len(back.Results) == 1 {
		if c, ok := ast.Unparen(back.Results[0]).(*ast.CallExpr); ok {
			if inner := s.declared(c); inner != nil {
				for i := range results.Len() {
					if s.holdsPointers(results.At(i).Type()) {
						s.join(inner.Signature().Results().At(i), results.At(i))
						s.next[results.At(i)] = append(s.next[results.At(i)], inner.Signature().Results().At(i))
						s.leads = append(s.leads, lead{s.info, c, i, results.At(i)})
					}
				}
			}
		}
	}
}

func (s *sharer) writes(n ast.Node) {
	var places []ast.Expr
	switch v := n.(type) {
	case *ast.AssignStmt:
		places = v.Lhs
	case *ast.IncDecStmt:
		places = []ast.Expr{v.X}
	case *ast.RangeStmt:
		if v.Tok == token.ASSIGN {
			places = slices.DeleteFunc([]ast.Expr{v.Key, v.Value}, func(x ast.Expr) bool { return x == nil })
		}
	}
	for _, x := range places {
		s.written(ast.Unparen(x))
	}
}

func (s *sharer) written(x ast.Expr) {
	switch v := x.(type) {
	case *ast.Ident:
		if obj, ok := s.info.Uses[v].(*types.Var); ok && s.holders[obj] {
			s.allFields(obj.Type())
		}
	case *ast.StarExpr:
		if s.points(s.info.TypeOf(v.X)) {
			s.allFields(s.info.TypeOf(v))
		}
	case *ast.IndexExpr:
		s.written(ast.Unparen(v.X))
	case *ast.SelectorExpr:
		field := s.place(v)
		if field == nil || !field.IsField() || s.locks.lockedField(field) {
			return
		}
		owner, reached := s.owner(v.X)
		if !reached {
			return
		}
		s.cells[field] = true
		if s.holdsPointers(field.Type()) && (owner == nil || s.holders[owner] || s.form(owner) != borrowedForm) && leadsTo(field.Type(), field) {
			s.looping[field] = true
		}
	}
}

func (s *sharer) owner(x ast.Expr) (*types.Var, bool) {
	for {
		x = ast.Unparen(x)
		if s.points(s.info.TypeOf(x)) {
			return s.place(x), true
		}
		switch v := x.(type) {
		case *ast.Ident:
			obj := s.place(v)
			return obj, s.holders[obj]
		case *ast.SelectorExpr:
			x = v.X
		case *ast.IndexExpr:
			x = v.X
		case *ast.StarExpr:
			x = v.X
		default:
			return nil, false
		}
	}
}

func (s *sharer) allFields(t types.Type) {
	record, ok := t.Underlying().(*types.Struct)
	if !ok {
		return
	}
	for f := range record.Fields() {
		s.cells[f.Origin()] = true
		if s.holdsPointers(f.Type()) && leadsTo(f.Type(), f.Origin()) {
			s.looping[f.Origin()] = true
		}
	}
}

func leadsTo(from types.Type, field *types.Var) bool {
	seen := map[types.Type]bool{}
	var leads func(types.Type) bool
	leads = func(t types.Type) bool {
		t = types.Unalias(t)
		if seen[t] {
			return false
		}
		seen[t] = true
		switch v := t.Underlying().(type) {
		case *types.Basic:
			return false
		case *types.Pointer:
			return leads(v.Elem())
		case *types.Slice:
			return leads(v.Elem())
		case *types.Array:
			return leads(v.Elem())
		case *types.Map:
			return leads(v.Key()) || leads(v.Elem())
		case *types.Struct:
			for f := range v.Fields() {
				if f.Origin() == field || leads(f.Type()) {
					return true
				}
			}
			return false
		}
		return true
	}
	return leads(from)
}
