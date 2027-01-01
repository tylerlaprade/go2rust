package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

type present struct {
	root  *types.Var
	field *types.Var
	owned bool
	fresh bool
	name  string
}

type presence struct {
	bound  map[ast.Expr]*present
	tests  map[*ast.BinaryExpr]*present
	guards map[*ast.IfStmt]*present
	chains map[ast.Expr]*present
	active map[string]bool
}

func (j *judge) planPresence() {
	j.presence = presence{map[ast.Expr]*present{}, map[*ast.BinaryExpr]*present{}, map[*ast.IfStmt]*present{}, map[ast.Expr]*present{}, map[string]bool{}}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch v := n.(type) {
			case *ast.IfStmt:
				j.testedBy(v.Cond, v.Body, nil)
			case *ast.ForStmt:
				if v.Cond != nil {
					j.testedBy(v.Cond, v.Body, v.Post)
				}
			}
		}
	}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			if v, ok := n.(*ast.BinaryExpr); ok {
				j.testedWithin(v)
			}
		}
	}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch v := n.(type) {
			case *ast.FuncDecl:
				if v.Body != nil {
					j.guardedIn(v.Body.List, j.TypesInfo.Scopes[v.Type])
				}
			case *ast.BlockStmt:
				if _, outermost := j.reader.parents[v].(*ast.FuncDecl); !outermost {
					j.guardedIn(v.List, j.TypesInfo.Scopes[v])
				}
			case *ast.CaseClause:
				j.guardedIn(v.Body, j.TypesInfo.Scopes[v])
			}
		}
	}
}

func chain(x ast.Expr, op token.Token) []ast.Expr {
	if both, ok := ast.Unparen(x).(*ast.BinaryExpr); ok && both.Op == op {
		return append(chain(both.X, op), chain(both.Y, op)...)
	}
	return []ast.Expr{ast.Unparen(x)}
}

func conjuncts(x ast.Expr) []ast.Expr { return chain(x, token.LAND) }

func (j *judge) testedWithin(v *ast.BinaryExpr) {
	proof := map[token.Token]token.Token{token.LAND: token.NEQ, token.LOR: token.EQL}[v.Op]
	if proof == token.ILLEGAL {
		return
	}
	if outer, ok := j.reader.parents[j.reader.outer(v)].(*ast.BinaryExpr); ok && outer.Op == v.Op {
		return
	}
	all := chain(v, v.Op)
	if slices.ContainsFunc(all, j.testedByLet) {
		return
	}
	for i, one := range all {
		place := j.comparedWithNil(one, proof)
		if place == nil {
			continue
		}
		at := j.placeOf(place)
		if at == nil {
			continue
		}
		var region []ast.Node
		for _, later := range all[i+1:] {
			region = append(region, later)
		}
		uses := j.usesOf(at, region)
		if len(uses) == 0 || slices.ContainsFunc(uses, j.testedForNil) || !j.keepsField(at, region) {
			continue
		}
		at.fresh = at.field != nil
		for _, use := range uses {
			j.bound[use] = at
		}
		j.chains[one] = at
	}
}

func (j *judge) testedByLet(x ast.Expr) bool {
	test, ok := x.(*ast.BinaryExpr)
	return ok && j.tests[test] != nil
}

func (j *judge) comparedWithNil(x ast.Expr, op token.Token) ast.Expr {
	test, ok := ast.Unparen(x).(*ast.BinaryExpr)
	if !ok || test.Op != op {
		return nil
	}
	place := besideNil(j.TypesInfo, test)
	if place == nil || !j.sharedPointer(j.TypesInfo.TypeOf(place)) || !j.optional(place) {
		return nil
	}
	return ast.Unparen(place)
}

func (j *judge) placeOf(x ast.Expr) *present {
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		if obj, ok := j.TypesInfo.Uses[v].(*types.Var); ok && !obj.IsField() && obj.Kind() != types.ResultVar && obj.Parent() != obj.Pkg().Scope() {
			return &present{root: obj}
		}
	case *ast.SelectorExpr:
		at := j.placeOf(v.X)
		pick := j.TypesInfo.Selections[v]
		if at != nil && at.field == nil && pick != nil && pick.Kind() == types.FieldVal && len(pick.Index()) == 1 {
			at.field = pick.Obj().(*types.Var).Origin()
			at.owned = j.cells[at.field]
			return at
		}
	}
	return nil
}

func (j *judge) usesOf(at *present, region []ast.Node) []ast.Expr {
	var uses []ast.Expr
	for _, n := range region {
		for n := range ast.Preorder(n) {
			x, ok := n.(ast.Expr)
			if !ok {
				continue
			}
			if _, bracket := x.(*ast.ParenExpr); bracket {
				continue
			}
			if use := j.placeOf(x); use != nil && use.root == at.root && use.field == at.field {
				uses = append(uses, x)
			}
		}
	}
	return uses
}

func (j *judge) assignedIn(region []ast.Node, to func(ast.Expr) bool) []*ast.AssignStmt {
	var all []*ast.AssignStmt
	for _, n := range region {
		for n := range ast.Preorder(n) {
			if set, ok := n.(*ast.AssignStmt); ok && slices.ContainsFunc(set.Lhs, to) {
				all = append(all, set)
			}
		}
	}
	return all
}

func (j *judge) keepsField(at *present, region []ast.Node) bool {
	if at.field == nil {
		return true
	}
	if len(j.assignedIn(region, func(x ast.Expr) bool {
		switch v := ast.Unparen(x).(type) {
		case *ast.SelectorExpr:
			return j.TypesInfo.Uses[v.Sel] == types.Object(at.field)
		case *ast.StarExpr:
			return true
		case *ast.Ident:
			return j.owners[j.object(v)]
		}
		return false
	})) > 0 || j.changesRoot(at.root, region) {
		return false
	}
	if !at.owned {
		return true
	}
	return !slices.ContainsFunc(region, func(n ast.Node) bool {
		for n := range ast.Preorder(n) {
			if c, ok := n.(*ast.CallExpr); ok {
				if fn := j.callee(c); fn != nil && fn.Pkg() != nil && j.reader.local[fn.Pkg()] {
					return true
				}
			}
		}
		return false
	})
}

func (j *judge) changesRoot(root *types.Var, region []ast.Node) bool {
	for _, n := range region {
		for n := range ast.Preorder(n) {
			if c, ok := n.(*ast.CallExpr); ok && slices.ContainsFunc(j.changedPlaces(c), func(place ast.Expr) bool {
				changed, _ := j.rootOf(place)
				return changed == types.Object(root)
			}) {
				return true
			}
		}
	}
	return false
}

func (j *judge) testedBy(cond ast.Expr, body *ast.BlockStmt, post ast.Stmt) {
	all := conjuncts(cond)
	for i, one := range all {
		place := j.comparedWithNil(one, token.NEQ)
		if place == nil {
			continue
		}
		at := j.placeOf(place)
		if at == nil {
			continue
		}
		var region []ast.Node
		for _, later := range all[i+1:] {
			region = append(region, later)
		}
		region = append(region, body)
		if post != nil {
			region = append(region, post)
		}
		if !j.keepsField(at, region) {
			continue
		}
		sets := j.assignedIn(region, func(x ast.Expr) bool { return j.object(x) == types.Object(at.root) })
		uses := j.usesOf(at, region)
		if !movesOn(sets, body.List, post, uses) || slices.ContainsFunc(uses, j.testedForNil) {
			continue
		}
		at.fresh = len(sets) == 1 || at.field != nil
		for _, use := range uses {
			if len(sets) == 0 || ast.Unparen(sets[0].Lhs[0]) != use {
				j.bound[use] = at
			}
		}
		j.tests[one.(*ast.BinaryExpr)] = at
	}
}

func movesOn(sets []*ast.AssignStmt, steps []ast.Stmt, post ast.Stmt, uses []ast.Expr) bool {
	if len(sets) == 0 {
		return true
	}
	set := sets[0]
	if len(sets) > 1 || len(set.Lhs) != 1 {
		return false
	}
	if ast.Stmt(set) == post {
		return true
	}
	return slices.Contains(steps, ast.Stmt(set)) && !slices.ContainsFunc(uses, func(use ast.Expr) bool {
		return use.Pos() >= set.End() || post != nil && use.Pos() >= post.Pos() && use.Pos() < post.End()
	})
}

func (j *judge) leaves(body *ast.BlockStmt) bool {
	if len(body.List) == 0 {
		return false
	}
	switch v := body.List[len(body.List)-1].(type) {
	case *ast.ReturnStmt:
		return true
	case *ast.BranchStmt:
		return v.Tok == token.BREAK || v.Tok == token.CONTINUE
	case *ast.ExprStmt:
		return j.builtin(v.X) == "panic" || j.functionName(v.X) == "os.Exit"
	}
	return false
}

func (j *judge) guardedIn(list []ast.Stmt, scope *types.Scope) {
	for i, s := range list {
		test, ok := s.(*ast.IfStmt)
		if !ok || test.Init != nil || test.Else != nil || !j.leaves(test.Body) {
			continue
		}
		place := j.comparedWithNil(test.Cond, token.EQL)
		if place == nil {
			continue
		}
		at := j.placeOf(place)
		if at == nil {
			continue
		}
		var region []ast.Node
		for _, later := range list[i+1:] {
			region = append(region, later)
		}
		uses := j.usesOf(at, region)
		if len(uses) == 0 || slices.ContainsFunc(uses, func(x ast.Expr) bool { return j.bound[x] != nil || j.testedForNil(x) }) {
			continue
		}
		for _, use := range uses {
			j.bound[use] = at
		}
		sets := j.assignedIn(region, func(x ast.Expr) bool { return j.object(x) == types.Object(at.root) })
		if at.field != nil {
			if !j.keepsField(at, region) || !movesOn(sets, list[i+1:], nil, uses) {
				for _, use := range uses {
					delete(j.bound, use)
				}
				continue
			}
			at.fresh = true
			j.guards[test] = at
			continue
		}
		at.owned = at.root.Parent() == scope
		if len(sets) > 0 && !at.owned || slices.ContainsFunc(sets, func(set *ast.AssignStmt) bool { return len(set.Lhs) != 1 || j.optional(set.Rhs[0]) }) {
			for _, use := range uses {
				delete(j.bound, use)
			}
			continue
		}
		j.guards[test] = at
	}
}

func (j *judge) testedForNil(x ast.Expr) bool {
	whole := j.reader.outer(x)
	switch test := j.reader.parents[whole].(type) {
	case *ast.BinaryExpr:
		return besideNil(j.TypesInfo, test) != nil
	case *ast.SwitchStmt:
		return test.Tag == whole && slices.ContainsFunc(caseTests(test), func(test *ast.BinaryExpr) bool { return besideNil(j.TypesInfo, test) != nil })
	}
	return false
}

func (j *judge) mayBeNil(v *types.Var) bool { return v != nil && j.absent[v.Origin()] }

func (j *judge) optional(x ast.Expr) bool {
	x = ast.Unparen(x)
	if j.bound[x] != nil {
		return false
	}
	if j.TypesInfo.Types[x].IsNil() {
		return true
	}
	if c, ok := x.(*ast.CallExpr); ok {
		if j.used.reads[c] {
			return j.optional(c.Fun)
		}
		fn := j.sharer().declared(c)
		return fn != nil && fn.Signature().Results().Len() == 1 && j.mayBeNil(fn.Signature().Results().At(0))
	}
	return j.mayBeNil(j.sharer().place(x))
}

func (j *judge) movesParameter(set *ast.AssignStmt) {
	for i, to := range set.Lhs {
		v, ok := j.object(to).(*types.Var)
		if !ok || !isParameter(v) || !j.sharedPointer(v.Type()) {
			continue
		}
		if j.pointsInside(v) {
			j.no(to, "a parameter or receiver is moved to the address of something inside a list")
		}
		if v.Kind() != types.RecvVar {
			continue
		}
		absent := true
		if len(set.Lhs) == len(set.Rhs) {
			absent = j.optional(set.Rhs[i])
		} else if c, ok := ast.Unparen(set.Rhs[0]).(*ast.CallExpr); ok {
			if fn := j.sharer().declared(c); fn != nil {
				absent = j.mayBeNil(fn.Signature().Results().At(i))
			}
		}
		if absent {
			j.no(to, "a method's receiver is moved to a pointer that may be nil")
		}
	}
}

func (j *judge) sharer() *sharer { return &sharer{j.reader, j.sharing, j.TypesInfo} }

func (e *writer) unused(name string) string {
	name = snakeCase(name)
	if e.namedHere(name) || e.active[name] || reserved(name) {
		return e.temp(name)
	}
	return name
}

func (e *writer) namedHere(name string) bool {
	for n := range ast.Preorder(e.fn.Node) {
		id, ok := n.(*ast.Ident)
		if !ok || snakeCase(id.Name) != name {
			continue
		}
		switch obj := e.TypesInfo.ObjectOf(id).(type) {
		case *types.Var:
			if !obj.IsField() {
				return true
			}
		case *types.Func:
			if obj.Signature().Recv() == nil {
				return true
			}
		case *types.TypeName:
		default:
			return true
		}
	}
	return false
}

func (e *writer) boundName(at *present) string {
	if at.fresh {
		return at.name
	}
	return e.name(at.root)
}

func (e *writer) namePresent(at *present) {
	if at.fresh {
		var named string
		switch {
		case at.field != nil:
			named = at.field.Name()
		case pointedParameter(at.root.Type()) != nil:
			named = "value"
		default:
			named = pointedRecord(at.root.Type()).Obj().Name()
		}
		at.name = e.unused(named)
		e.active[at.name] = true
	}
}

func (e *writer) provenChain(v *ast.BinaryExpr) string {
	all := chain(v, v.Op)
	if !slices.ContainsFunc(all, func(x ast.Expr) bool { return e.chains[x] != nil }) {
		return ""
	}
	return "(" + e.chainFrom(all, v.Op) + ")"
}

func (e *writer) chainFrom(all []ast.Expr, op token.Token) string {
	at := e.chains[all[0]]
	if at == nil {
		if len(all) == 1 {
			return e.expr(all[0])
		}
		return e.expr(all[0]) + " " + op.String() + " " + e.chainFrom(all[1:], op)
	}
	place := besideNil(e.TypesInfo, all[0].(*ast.BinaryExpr))
	from := e.expr(place)
	if h := e.holding(place); h.form != reference && !h.passing {
		from += ".as_ref()"
	}
	e.namePresent(at)
	defer delete(e.active, at.name)
	method := ".is_some_and(|"
	if op == token.LOR {
		method = ".is_none_or(|"
	}
	return from + method + e.boundName(at) + "| " + e.chainFrom(all[1:], op) + ")"
}

func (e *writer) bindPresent(at *present, place ast.Expr) string {
	e.namePresent(at)
	from := e.expr(place)
	if h := e.holding(place); !h.lent() && !h.passing {
		from = "&" + from
	}
	return "let Some(" + e.boundName(at) + ") = " + from
}

func (e *writer) variable(x ast.Expr) *types.Var {
	v, _ := e.object(x).(*types.Var)
	return v
}

func (e *writer) forgetPresent(cond ast.Expr) {
	if cond == nil {
		return
	}
	for _, one := range conjuncts(cond) {
		if test, ok := one.(*ast.BinaryExpr); ok && e.tests[test] != nil {
			delete(e.active, e.tests[test].name)
		}
	}
}

func (e *writer) condition(cond ast.Expr) string {
	all := conjuncts(cond)
	if !slices.ContainsFunc(all, func(x ast.Expr) bool {
		test, ok := x.(*ast.BinaryExpr)
		return ok && e.tests[test] != nil
	}) {
		return e.expr(cond)
	}
	var parts []string
	for _, one := range all {
		if test, ok := one.(*ast.BinaryExpr); ok && e.tests[test] != nil {
			parts = append(parts, e.bindPresent(e.tests[test], besideNil(e.TypesInfo, test)))
			continue
		}
		parts = append(parts, e.expr(one))
	}
	return strings.Join(parts, " && ")
}

func (e *writer) foundFirst(v *ast.IfStmt) string {
	set, ok := v.Init.(*ast.AssignStmt)
	if !ok || set.Tok != token.DEFINE || len(set.Lhs) != 1 || v.Else != nil {
		return ""
	}
	test, ok := conjuncts(v.Cond)[0].(*ast.BinaryExpr)
	if !ok || e.tests[test] == nil || e.tests[test].fresh || types.Object(e.tests[test].root) != e.TypesInfo.Defs[set.Lhs[0].(*ast.Ident)] {
		return ""
	}
	e.tests[test].owned = true
	parts := []string{"let Some(" + e.changeable(e.tests[test].root) + e.name(e.tests[test].root) + ") = " + e.value(set.Rhs[0])}
	for _, one := range conjuncts(v.Cond)[1:] {
		parts = append(parts, e.expr(one))
	}
	return "if " + strings.Join(parts, " && ") + " " + e.stmt(v.Body)
}

func (e *writer) guard(v *ast.IfStmt) string {
	at := e.guards[v]
	if at.field != nil {
		return e.bindPresent(at, besideNil(e.TypesInfo, ast.Unparen(v.Cond).(*ast.BinaryExpr))) + " else " + strings.TrimSuffix(e.stmt(v.Body), "\n") + ";\n"
	}
	from := e.name(at.root)
	if !at.owned && !e.refersTo(at.root) {
		from = "&" + from
	}
	return "let Some(" + e.changeable(at.root) + e.name(at.root) + ") = " + from + " else " + strings.TrimSuffix(e.stmt(v.Body), "\n") + ";\n"
}

func (e *writer) wrapped(x ast.Expr, text string) string {
	to := e.goal[ast.Unparen(x)]
	if e.sharedPointer(e.typ(x)) && e.mayBeNil(to) && !e.optional(x) && !e.replacesBound(x) {
		return "Some(" + text + ")"
	}
	return text
}

func (e *writer) replacesBound(x ast.Expr) bool {
	x = e.reader.outer(x)
	set, ok := e.parents[x].(*ast.AssignStmt)
	if !ok || len(set.Lhs) != len(set.Rhs) {
		return false
	}
	return e.bound[ast.Unparen(set.Lhs[slices.Index(set.Rhs, x)])] != nil
}

func (e *writer) pointerOf(x ast.Expr) string {
	switch {
	case e.refers(x) && e.optional(x):
		return e.expr(x) + ".map(std::ptr::from_ref)"
	case e.optional(x):
		return e.expr(x) + ".as_ref().map(Rc::as_ptr)"
	case e.refers(x):
		return "Some(std::ptr::from_ref(" + e.expr(x) + "))"
	}
	return "Some(Rc::as_ptr(" + e.lendPointer(x) + "))"
}

func (e *writer) comparePointers(v *ast.BinaryExpr) string {
	not := ""
	if v.Op == token.NEQ {
		not = "!"
	}
	if place := besideNil(e.TypesInfo, v); place != nil {
		if v.Op == token.NEQ {
			return e.expr(place) + ".is_some()"
		}
		return e.expr(place) + ".is_none()"
	}
	if !e.optional(v.X) && !e.optional(v.Y) && (e.refers(v.X) || e.refers(v.Y)) {
		return not + "std::ptr::eq(" + e.referenceTo(v.X) + ", " + e.referenceTo(v.Y) + ")"
	}
	e.uses("Rc")
	if !e.optional(v.X) && !e.optional(v.Y) {
		return not + "Rc::ptr_eq(" + e.lendPointer(v.X) + ", " + e.lendPointer(v.Y) + ")"
	}
	return "(" + e.pointerOf(v.X) + " " + v.Op.String() + " " + e.pointerOf(v.Y) + ")"
}

func (e *writer) held(v *types.Var) string {
	t := v.Type()
	list := borrowedList(t)
	pointer := t
	if list != nil {
		pointer = list.Elem()
	}
	if !e.sharedPointer(pointer) {
		return e.rust(t)
	}
	held := e.rust(pointer)
	if e.pointsInside(v) {
		held = "&" + e.rust(pointer.(*types.Pointer).Elem())
	}
	if e.mayBeNil(v) {
		held = "Option<" + held + ">"
	}
	if list != nil {
		return "Vec<" + held + ">"
	}
	return held
}

func (j *judge) ownLinks(t types.Type) []*types.Var {
	record, ok := t.Underlying().(*types.Struct)
	if !ok {
		return nil
	}
	var links []*types.Var
	for f := range record.Fields() {
		if j.sharedPointer(f.Type()) && pointedRecord(f.Type()) == declaredType(t) {
			links = append(links, f)
		}
	}
	return links
}

func (e *writer) unlinking(name string, t types.Type) string {
	links := e.ownLinks(t)
	if len(links) == 0 {
		return ""
	}
	e.uses("Rc")
	letters := e.letters(t.(*types.Named).TypeParams())
	next := e.linkName(name)
	change := ""
	var own, its []string
	for _, f := range links {
		if !e.cells[f] {
			change = surelyMut
		}
		own = append(own, "self."+e.name(f)+".take()")
		its = append(its, next+"."+e.name(f)+".take()")
	}
	head := "\nimpl" + letters + " Drop for " + name + letters + " {\nfn drop(&mut self) {\n"
	if len(links) == 1 {
		return head + "let mut next = " + own[0] + ";\nwhile let Some(" + change + next + ") = next.and_then(Rc::into_inner) {\nnext = " + its[0] + ";\n}\n}\n}\n"
	}
	return head + "let mut rest = vec![" + strings.Join(own, ", ") + "];\nwhile let Some(next) = rest.pop() {\nif let Some(" + change + next + ") = next.and_then(Rc::into_inner) {\nrest.extend([" + strings.Join(its, ", ") + "]);\n}\n}\n}\n}\n"
}

func (e *writer) linkName(name string) string {
	name = snakeCase(unmarked(name))
	if name == "next" || name == "rest" || reserved(name) {
		return name + "_"
	}
	return name
}

func (e *writer) everyField(t types.Type, given []string) []string {
	all := slices.Clone(given)
	for f := range t.Underlying().(*types.Struct).Fields() {
		name := e.name(f) + ": "
		if slices.ContainsFunc(given, func(item string) bool { return strings.HasPrefix(item, name) }) {
			continue
		}
		value := e.zero(f.Type())
		if e.cells[f.Origin()] {
			value = e.cellKind(f.Origin().Type()) + "::new(" + value + ")"
		}
		all = append(all, name+value)
	}
	return all
}

func (e *writer) boundAt(x ast.Expr) *present {
	x = ast.Unparen(x)
	if c, ok := x.(*ast.CallExpr); ok && e.used.reads[c] {
		x = c.Fun
	}
	return e.bound[x]
}

func (e *writer) passBound(x ast.Expr, at *present, text string) string {
	if at.field == nil && e.refersTo(at.root) {
		return text
	}
	set, ok := e.parents[e.reader.outer(x)].(*ast.AssignStmt)
	if at.fresh && at.owned && ok && len(set.Lhs) == 1 && e.object(set.Lhs[0]) == types.Object(at.root) {
		return text
	}
	return text + ".clone()"
}

func (e *writer) refersTo(v *types.Var) bool {
	return e.lendsShared(v) || e.sharedPointer(v.Type()) && e.pointsInside(v)
}

func (e *writer) referenceTo(x ast.Expr) string {
	if address, ok := ast.Unparen(x).(*ast.UnaryExpr); ok && !e.shared(e.object(address.X)) {
		return "&" + e.expr(address.X)
	}
	if e.refers(x) {
		return e.expr(x)
	}
	return "&" + e.holding(x).stars() + e.expr(x)
}
