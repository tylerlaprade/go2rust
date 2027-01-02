package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

type lentPlace struct {
	place   ast.Expr
	to      *types.Var
	mutable bool
}

func pointee(x ast.Expr) ast.Expr {
	switch v := ast.Unparen(x).(type) {
	case *ast.StarExpr:
		return pointee(v.X)
	case *ast.UnaryExpr:
		if v.Op == token.AND {
			return pointee(v.X)
		}
	}
	return x
}

func (l *lending) takesPointer(method types.Object) bool {
	fn, ok := method.(*types.Func)
	return ok && fn != nil && fn.Signature().Recv() != nil && l.lentPointer(fn.Signature().Recv().Type())
}

func (l *lending) lendsRecord(to *types.Var) bool { return to != nil && l.lentPointer(to.Type()) }

func (j *judge) lentTo(c *ast.CallExpr) []lentPlace {
	fn := j.callee(c)
	if fn == nil {
		return nil
	}
	var all []lentPlace
	if sel, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok {
		recv := fn.Signature().Recv()
		borrow := j.takesPointer(fn) || recv != nil && namedRows(recv.Type())
		if borrow || j.lendsShared(recv) {
			all = append(all, lentPlace{pointee(sel.X), recv, borrow && j.mutable[recv]})
		}
	}
	for _, x := range c.Args {
		if to := j.parameter(c, x); j.lendsRecord(to) || j.lendsShared(to) {
			all = append(all, lentPlace{pointee(x), to, j.lendsRecord(to) && j.mutable[to]})
		}
	}
	return all
}

func (j *judge) changedPlaces(c *ast.CallExpr) []ast.Expr {
	var places []ast.Expr
	for _, lent := range j.lentTo(c) {
		if lent.mutable {
			places = append(places, lent.place)
		}
	}
	return places
}

func (j *judge) rootOf(x ast.Expr) (types.Object, []types.Object) {
	var way []types.Object
	for {
		switch v := ast.Unparen(x).(type) {
		case *ast.Ident:
			return j.TypesInfo.ObjectOf(v), way
		case *ast.SelectorExpr:
			way = append([]types.Object{j.TypesInfo.ObjectOf(v.Sel)}, way...)
			x = v.X
		case *ast.IndexExpr:
			way = append([]types.Object{nil}, way...)
			x = v.X
		case *ast.StarExpr:
			x = v.X
		case *ast.UnaryExpr:
			if v.Op != token.AND {
				return nil, nil
			}
			x = v.X
		default:
			return nil, nil
		}
	}
}

func (j *judge) overlap(a, b ast.Expr) bool {
	one, first := j.rootOf(a)
	two, second := j.rootOf(b)
	if one == nil || one != two {
		return false
	}
	for i := range min(len(first), len(second)) {
		if first[i] == nil || second[i] == nil {
			return true
		}
		if first[i] != second[i] {
			return false
		}
	}
	return true
}

func (j *judge) checkLending(c *ast.CallExpr) {
	all := j.lentTo(c)
	for i, one := range all {
		if j.throughCell(one.place) && !j.sharedPointer(j.TypesInfo.TypeOf(one.place)) {
			j.no(one.place, "a part of a shared record is lent")
		}
		if root, _ := j.rootOf(one.place); one.mutable && root != nil {
			j.changed(one.place)
		}
		if one.mutable && j.insideShared(one.place) {
			j.no(one.place, "a part of a shared record is changed by a call")
		}
		for _, two := range all[i+1:] {
			if (one.mutable || two.mutable) && j.overlap(one.place, two.place) {
				j.no(c, "one call is lent the same record twice and changes it")
			}
			if one.mutable && j.foundBy(two.place, one.place) || two.mutable && j.foundBy(one.place, two.place) {
				j.no(c, "a record is lent from a place found by reading another record this call changes")
			}
		}
	}
	j.lendsSlots(c, all)
	j.lendsLists(c)
	if !slices.Contains(j.heldFirst(c), true) {
		return
	}
	if sel, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && !j.takesPointer(j.callee(c)) && j.TypesInfo.Selections[sel] != nil {
		for _, x := range c.Args {
			if slices.ContainsFunc(j.changesWithin(x), func(place ast.Expr) bool { return j.overlap(place, pointee(sel.X)) }) {
				j.no(c, "a method's own copy of a record is taken before an argument changes it")
			}
		}
	}
	for i, one := range all {
		_, whole := one.place.(*ast.CallExpr)
		sel, _ := ast.Unparen(c.Fun).(*ast.SelectorExpr)
		if receiver := i == 0 && sel != nil && one.place == pointee(sel.X); j.callsFunction(one.place) && (receiver || !whole) {
			j.no(c, "a record is found by a call while other arguments wait")
		}
	}
}

func (j *judge) insideShared(place ast.Expr) bool {
	for {
		place = ast.Unparen(place)
		if j.sharedPointer(j.TypesInfo.TypeOf(place)) || j.owners[j.object(place)] {
			return true
		}
		switch v := place.(type) {
		case *ast.SelectorExpr:
			place = v.X
		case *ast.IndexExpr:
			place = v.X
		case *ast.StarExpr:
			place = v.X
		default:
			return false
		}
	}
}

func (j *judge) foundBy(place, changed ast.Expr) bool {
	for n := range ast.Preorder(place) {
		if at, ok := n.(*ast.IndexExpr); ok && j.readsRootOf(at.Index, changed) {
			return true
		}
	}
	return false
}

func (j *judge) changesWithin(x ast.Expr) []ast.Expr {
	var places []ast.Expr
	for n := range ast.Preorder(x) {
		if c, ok := n.(*ast.CallExpr); ok {
			places = append(places, j.changedPlaces(c)...)
		}
	}
	return places
}

func (j *judge) textSource(x ast.Expr) ast.Expr {
	for {
		c, ok := ast.Unparen(x).(*ast.CallExpr)
		if !ok || !cutsText(j.functionName(c)) && !(j.TypesInfo.Types[c.Fun].IsType() && is(j.TypesInfo.TypeOf(c.Args[0]), types.IsString)) {
			return x
		}
		x = c.Args[0]
	}
}

func (j *judge) joined(x ast.Expr) []ast.Expr {
	x = j.textSource(x)
	if sum, ok := ast.Unparen(x).(*ast.BinaryExpr); ok && is(j.TypesInfo.TypeOf(sum), types.IsString) {
		return append(j.joined(sum.X), j.joined(sum.Y)...)
	}
	return []ast.Expr{x}
}

func (j *judge) readsWhatItChanges(at ast.Node, operands []ast.Expr) {
	for i, x := range operands {
		for _, place := range j.changesWithin(x) {
			for k, other := range operands {
				if i != k && slices.ContainsFunc(j.joined(other), func(part ast.Expr) bool { return j.overlap(place, part) }) {
					j.no(at, "one part of this reads a record that another part changes")
				}
			}
		}
	}
}

func (e *writer) reference(v *types.Var) string {
	if e.mutable[v] {
		return "&mut "
	}
	return "&"
}

func (e *writer) planBindings(body *ast.BlockStmt) {
	e.changedBindings = map[types.Object]bool{}
	mark := func(x ast.Expr) {
		if id, ok := ast.Unparen(x).(*ast.Ident); ok && e.TypesInfo.Defs[id] != nil {
			v, _ := e.TypesInfo.Defs[id].(*types.Var)
			if from := e.cursors[v]; from != nil && e.mutable[v] && !e.borrowing[from] {
				e.changedBindings[from] = true
			}
			return
		}
		for base := ast.Unparen(x); base != nil; {
			switch v := base.(type) {
			case *ast.SelectorExpr:
				if lock := e.locks.through[v]; lock != nil {
					lock.changed = true
					return
				}
				base = ast.Unparen(v.X)
			case *ast.IndexExpr:
				base = ast.Unparen(v.X)
			case *ast.StarExpr:
				if !e.lentPointer(e.typ(v.X)) {
					return
				}
				base = ast.Unparen(v.X)
			default:
				base = nil
			}
		}
		if at := e.boundAt(x); at != nil && at.reassigned {
			return
		}
		root, _ := e.rootOf(x)
		if root == nil || e.shared(root) || e.throughCell(x) {
			return
		}
		if _, indirect := root.Type().Underlying().(*types.Pointer); indirect && root != e.object(x) && !e.lentPointer(root.Type()) {
			return
		}
		if at, ok := x.(*ast.IndexExpr); ok && e.view(at.X) {
			return
		}
		if !e.sharedPointer(root.Type()) || root == e.object(x) {
			e.changedBindings[root] = true
		}
	}
	for n := range ast.Preorder(body) {
		for _, place := range e.changes(n) {
			if set, ok := n.(*ast.AssignStmt); ok && set.Tok == token.DEFINE {
				if id, ok := place.(*ast.Ident); ok && e.TypesInfo.Uses[id] != nil && !e.keepsItsPlace(id) {
					continue
				}
			}
			mark(place)
		}
		if c, ok := n.(*ast.CallExpr); ok {
			name := e.functionName(c)
			if slices.Contains(writesText, name) || name == "bufio.Writer.Flush" {
				receiver := c.Fun.(*ast.SelectorExpr).X
				if !e.flushes[e.object(receiver)] {
					mark(receiver)
				}
			}
		}
		if s, ok := n.(ast.Stmt); ok {
			if k := e.lookups[s]; k != nil && (k.kind == added || e.mutable[k.item]) {
				mark(k.owner())
			}
		}
	}
}

func (e *writer) changeable(v types.Object) string {
	if e.changedBindings[v] || e.keepsError[v] || e.lineReaders[v] || e.generators[v] {
		return "mut "
	}
	return ""
}

func (e *writer) lendRecord(x ast.Expr, to *types.Var) string {
	place := pointee(x)
	if e.holding(place).form == reference || e.loans[e.object(place)] {
		return e.expr(place).code
	}
	if at := e.slotAt(place); at != nil && e.mutable[to] {
		return e.slotMut(at)
	}
	if e.mutable[to] && e.throughMap(place) {
		return e.reference(to) + e.changedPlace(place)
	}
	return e.reference(to) + e.expr(place).code
}

func (e *writer) whole(p ast.Expr) rustExpr {
	place := pointee(p)
	if e.holding(place).form == reference && !e.lentCollection(e.typ(p)) {
		return e.expr(place).prefix("*")
	}
	return e.expr(place)
}

func (j *judge) readsRootOf(x ast.Expr, place ast.Expr) bool {
	root, _ := j.rootOf(place)
	for n := range ast.Preorder(x) {
		if id, ok := n.(*ast.Ident); ok && root != nil && j.TypesInfo.ObjectOf(id) == root {
			return true
		}
	}
	return false
}

func (j *judge) steady(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		switch v := n.(type) {
		case *ast.IndexExpr, *ast.SliceExpr:
			return false
		case *ast.BinaryExpr:
			if v.Op == token.QUO || v.Op == token.REM {
				return false
			}
		}
	}
	return !j.callsFunction(x)
}

func (j *judge) insideList(place ast.Expr) bool {
	for n := range ast.Preorder(place) {
		if at, ok := n.(*ast.IndexExpr); ok && borrowedList(j.TypesInfo.TypeOf(at.X)) != nil {
			return true
		}
	}
	return false
}

func (j *judge) heldFirst(c *ast.CallExpr) []bool {
	fn := j.callee(c)
	var lent []lentPlace
	receiver := 0
	if sel, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && j.takesPointer(fn) {
		lent = append(lent, lentPlace{pointee(sel.X), fn.Signature().Recv(), j.mutable[fn.Signature().Recv()]})
		if !j.insideList(pointee(sel.X)) && !j.hiddenByRust(sel, fn) {
			receiver = 1
		}
	}
	held, last := make([]bool, len(c.Args)), -1
	for i, x := range c.Args {
		if to := j.parameter(c, x); j.lendsRecord(to) {
			lent = append(lent, lentPlace{pointee(x), to, j.mutable[to]})
			continue
		}
		for k, one := range lent {
			if one.mutable && k >= receiver && j.readsRootOf(x, one.place) || slices.ContainsFunc(j.changesWithin(x), func(inner ast.Expr) bool { return j.overlap(inner, one.place) }) {
				held[i], last = true, i
			}
		}
	}
	runs := false
	for i := last; i >= 0; i-- {
		x := c.Args[i]
		if !held[i] && j.TypesInfo.Types[x].Value == nil {
			held[i] = j.callsFunction(x) || runs && !j.lendsRecord(j.parameter(c, x))
		}
		runs = runs || held[i] && j.callsFunction(x)
	}
	return held
}

func (e *writer) heldArguments(c *ast.CallExpr) (string, string) {
	args := e.argumentList(c)
	var before strings.Builder
	for i, held := range e.heldFirst(c) {
		if !held {
			continue
		}
		name, value, start := e.temp("value", "result", "saved"), args[i], "let "
		args[i] = name
		if to := e.parameter(c, c.Args[i]); e.lendsRecord(to) {
			value, args[i] = e.expr(pointee(c.Args[i])).code, e.reference(to)+name
			if e.mutable[to] {
				start = "let mut "
			}
		} else if e.lent[to] {
			value, args[i] = e.value(c.Args[i]).code, "&"+name
		}
		before.WriteString(start + name + " = " + value + ";\n")
	}
	return before.String(), strings.Join(args, ", ")
}

type leading struct {
	call         *ast.CallExpr
	before, code string
}

func (e *writer) lead(s ast.Stmt) *ast.CallExpr {
	first := func(xs []ast.Expr) *ast.CallExpr {
		constant, steady := true, true
		for _, x := range xs {
			c, ok := ast.Unparen(x).(*ast.CallExpr)
			if ok {
				held := e.heldFirst(c)
				if i := slices.Index(held, true); i >= 0 {
					for k, arg := range c.Args {
						steady = steady && (!held[k] || e.steady(arg))
					}
					if constant || steady {
						return c
					}
					return nil
				}
			}
			constant = constant && e.TypesInfo.Types[x].Value != nil
			steady = steady && e.steady(x)
		}
		return nil
	}
	switch v := s.(type) {
	case *ast.ExprStmt:
		if c, ok := v.X.(*ast.CallExpr); ok {
			if fn := e.callee(c); fn != nil && fn.Pkg() != nil && fn.Pkg().Path() == "fmt" {
				return first(c.Args)
			}
		}
	case *ast.AssignStmt:
		if len(v.Rhs) == 1 && !slices.ContainsFunc(v.Lhs, func(x ast.Expr) bool { return !e.steady(x) }) {
			return first(v.Rhs)
		}
	case *ast.ReturnStmt:
		if len(v.Results) == 1 {
			return first(v.Results)
		}
	}
	return nil
}

func (e *writer) led(s ast.Stmt) string {
	e.leading = leading{call: e.lead(s)}
	code := e.stmt(s)
	before := e.leading.before
	e.leading = leading{}
	return before + code
}
