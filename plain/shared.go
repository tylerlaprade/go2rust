package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"maps"
	"strings"

	"golang.org/x/tools/go/ast/astutil"
	"golang.org/x/tools/go/packages"
)

type cellUse struct {
	reads     map[*ast.CallExpr]bool
	accessors map[*types.Var]bool
	replaced  map[*types.Named]bool
}

func newCellUse() *cellUse {
	return &cellUse{reads: map[*ast.CallExpr]bool{}, accessors: map[*types.Var]bool{}, replaced: map[*types.Named]bool{}}
}

func (j *judge) sharedPointer(t types.Type) bool {
	return pointedParameter(t) != nil || t != nil && j.reader.recordPointer(t) && !j.lentPointer(t) && !j.records[pointedRecord(t)]
}

func (j *judge) lendsShared(to *types.Var) bool {
	return to != nil && j.sharedPointer(to.Type()) && j.form(to) == lentForm
}

func (j *judge) holdsCounted(t types.Type) bool {
	return searchTypes(t, func(t types.Type, visit func(types.Type) bool) bool {
		if j.sharedPointer(t) {
			return true
		}
		switch v := t.Underlying().(type) {
		case *types.Slice:
			return visit(v.Elem())
		case *types.Array:
			return visit(v.Elem())
		case *types.Struct:
			for f := range v.Fields() {
				if visit(f.Type()) {
					return true
				}
			}
		}
		return false
	})
}

func (j *judge) hasCells(t types.Type) bool {
	switch v := t.Underlying().(type) {
	case *types.Array:
		return j.hasCells(v.Elem())
	case *types.Struct:
		for f := range v.Fields() {
			if j.cells[f.Origin()] || j.hasCells(f.Type()) {
				return true
			}
		}
	}
	return false
}

func (j *judge) cellField(x ast.Expr) *types.Var {
	sel, ok := ast.Unparen(x).(*ast.SelectorExpr)
	if !ok {
		return nil
	}
	f, ok := j.TypesInfo.Uses[sel.Sel].(*types.Var)
	if !ok || !j.cells[f.Origin()] {
		return nil
	}
	return f.Origin()
}

func (j *judge) throughCell(x ast.Expr) bool {
	for {
		x = ast.Unparen(x)
		if j.cellField(x) != nil {
			return true
		}
		switch v := x.(type) {
		case *ast.SelectorExpr:
			x = v.X
		case *ast.IndexExpr:
			x = v.X
		default:
			return false
		}
		if j.sharedPointer(j.TypesInfo.TypeOf(x)) {
			return false
		}
	}
}

func (j *judge) planHolders() {
	for _, obj := range j.TypesInfo.Defs {
		if v, ok := obj.(*types.Var); ok && j.holders[v] && j.sharedPointer(types.NewPointer(v.Type())) {
			j.owners[v] = true
		}
	}
}

func (j *judge) checkSharing() {
	j.checkInstances()
	for id, obj := range j.TypesInfo.Defs {
		v, ok := obj.(*types.Var)
		if !ok {
			continue
		}
		if v.IsField() && j.cells[v] {
			j.checkCell(id, v)
		}
		j.checkForm(id, v)
	}
	j.checkInside()
	for _, f := range j.Syntax {
		for _, d := range f.Decls {
			fn, ok := d.(*ast.FuncDecl)
			if !ok || fn.Type.Results == nil {
				continue
			}
			for result := range j.TypesInfo.Defs[fn.Name].(*types.Func).Signature().Results().Variables() {
				if result.Name() == "" {
					j.checkForm(fn.Type.Results, result)
				}
			}
		}
	}
}

func (j *judge) checkForm(at ast.Node, v *types.Var) {
	t := v.Type()
	if list := borrowedList(t); list != nil {
		t = list.Elem()
	}
	if !j.sharedPointer(t) {
		return
	}
	switch j.form(v) {
	case unsettled:
		if from := j.from[j.root(v)]; from == (origins{inside: true}) {
			j.no(at, "the address of something inside a record is kept in another")
			return
		}
		j.no(at, "a pointer comes from a place no rule follows, or leads both to a record of its own and into another")
	case borrowedForm, lentForm, countedForm:
	}
	if v.IsField() && leadsTo(v.Type(), v) && (borrowedList(v.Type()) != nil || j.ownerOf(v) != types.Type(pointedRecord(t))) {
		j.no(at, "records are linked through a list or another record, which Rust would free one inside another")
	}
	if j.looping[v] {
		j.no(at, "records can point to each other in a circle, which Rust would never free")
	}
	if v.Embedded() {
		j.no(at, "a shared record is part of another without a name of its own")
	}
}

func (j *judge) checkCell(at *ast.Ident, f *types.Var) {
	switch f.Type().Underlying().(type) {
	case *types.Slice, *types.Map, *types.Array:
		j.no(at, "a list or map inside a shared record is changed")
	}
	if f.Embedded() {
		j.no(at, "a record inside a shared one is replaced")
	}
	if owner := j.ownerOf(f); owner != nil && (j.hasMethod(owner, unmarked(j.rustName(f))) || j.hasMethod(owner, "replace")) {
		j.no(at, "a shared record has a method with the name of the one that reads or replaces its fields")
	}
}

func (j *judge) ownerOf(f *types.Var) types.Type {
	for _, name := range j.Types.Scope().Names() {
		t, ok := j.Types.Scope().Lookup(name).(*types.TypeName)
		if !ok {
			continue
		}
		record, ok := t.Type().Underlying().(*types.Struct)
		if !ok {
			continue
		}
		for field := range record.Fields() {
			if field == f {
				return t.Type()
			}
		}
	}
	return nil
}

func (j *judge) addressShared(x *ast.UnaryExpr) bool {
	if x.Op != token.AND || !j.sharedPointer(j.TypesInfo.TypeOf(x)) {
		return false
	}
	switch v := ast.Unparen(x.X).(type) {
	case *ast.CompositeLit:
		return true
	case *ast.Ident:
		if j.owners[j.TypesInfo.Uses[v]] || j.handed[x] {
			return true
		}
	}
	if j.pointsInside(j.goal[x]) {
		return !j.throughCell(x.X)
	}
	c, ok := j.parents[j.reader.outer(x)].(*ast.CallExpr)
	return ok && j.lendsShared(j.parameter(c, x)) && !j.throughCell(x.X)
}

func (j *judge) comparesShared(x *ast.BinaryExpr) {
	if place := besideNil(j.TypesInfo, x); place != nil && j.sharedPointer(j.TypesInfo.TypeOf(place)) {
		if v, ok := j.object(place).(*types.Var); ok && v.Kind() == types.RecvVar {
			j.no(x, "a method tests whether its receiver is nil")
		}
	}
	if t := j.TypesInfo.TypeOf(x.X); !j.sharedPointer(t) && j.holdsCounted(t) {
		j.no(x, "two records that hold pointers are compared")
	}
}

func (j *judge) methodOfShared(sel *ast.SelectorExpr) bool {
	pick := j.TypesInfo.Selections[sel]
	return pick != nil && pick.Kind() == types.MethodExpr && j.sharedPointer(pick.Obj().(*types.Func).Signature().Recv().Type())
}

func (j *judge) methodOfNil(sel *ast.SelectorExpr) bool {
	pick := j.TypesInfo.Selections[sel]
	return pick != nil && pick.Kind() == types.MethodVal && j.sharedPointer(j.TypesInfo.TypeOf(sel.X)) && j.optional(sel.X)
}

func knownVariables(p *packages.Package) map[types.Object]bool {
	known := map[types.Object]bool{}
	for _, obj := range p.TypesInfo.Defs {
		known[obj] = true
	}
	return known
}

func (j *judge) readCells() {
	info := j.TypesInfo
	value, err := types.Eval(token.NewFileSet(), nil, token.NoPos, "0")
	if err != nil {
		panic(err)
	}
	value.Value = nil
	written := map[ast.Node]bool{}
	for _, f := range j.Syntax {
		astutil.Apply(f, func(c *astutil.Cursor) bool {
			switch v := c.Node().(type) {
			case *ast.AssignStmt:
				for _, x := range v.Lhs {
					written[ast.Unparen(x)] = true
					if setsOld(info, v, x) {
						j.marksReplaced(x)
					}
				}
				if field := j.cellField(v.Lhs[0]); field != nil && v.Tok != token.ASSIGN {
					j.used.accessors[field] = true
				}
			case *ast.IncDecStmt:
				written[ast.Unparen(v.X)] = true
			}
			return true
		}, func(c *astutil.Cursor) bool {
			sel, ok := c.Node().(*ast.SelectorExpr)
			if !ok || written[sel] {
				return true
			}
			field := j.cellField(sel)
			if field == nil {
				return true
			}
			read := &ast.CallExpr{Fun: sel, Lparen: sel.End(), Rparen: sel.End()}
			value.Type = info.TypeOf(sel)
			info.Types[read] = value
			j.used.reads[read] = true
			j.used.accessors[field] = true
			j.parents[read], j.parents[sel] = c.Parent(), read
			c.Replace(read)
			return true
		})
	}
}

func onlyReadOutside(judges []*judge, made map[types.Object]bool) map[*types.Var]bool {
	onlyRead, set := map[*types.Var]bool{}, map[*types.Var]bool{}
	for _, j := range judges {
		reads := map[*ast.Ident]bool{}
		for c := range j.used.reads {
			reads[c.Fun.(*ast.SelectorExpr).Sel] = true
		}
		for id, obj := range j.TypesInfo.Uses {
			if f, ok := obj.(*types.Var); ok && f.IsField() && f.Pkg() != j.Types {
				if reads[id] {
					onlyRead[f.Origin()] = true
				} else {
					set[f.Origin()] = true
				}
			}
		}
	}
	maps.DeleteFunc(onlyRead, func(f *types.Var, _ bool) bool { return set[f] || made[f] })
	return onlyRead
}

func setsOld(info *types.Info, set *ast.AssignStmt, x ast.Expr) bool {
	id, ok := x.(*ast.Ident)
	return set.Tok == token.ASSIGN || set.Tok == token.DEFINE && ok && info.Uses[id] != nil
}

func (j *judge) marksReplaced(x ast.Expr) {
	x = ast.Unparen(x)
	_, star := x.(*ast.StarExpr)
	if star && j.sharedPointer(j.TypesInfo.TypeOf(x.(*ast.StarExpr).X)) || j.owners[j.object(x)] {
		if n, ok := types.Unalias(j.TypesInfo.TypeOf(x)).(*types.Named); ok {
			j.used.replaced[n.Origin()] = true
		}
	}
}

func (e *writer) uses(names ...string) {
	for _, name := range names {
		e.shares[name] = true
	}
}

func (e *writer) newShared(value string) string {
	e.uses("Rc")
	return "Rc::new(" + value + ")"
}

func (e *writer) sharingImports() []string {
	var cells, uses []string
	for _, name := range []string{"Cell", "RefCell"} {
		if e.shares[name] {
			cells = append(cells, name)
		}
	}
	switch len(cells) {
	case 0:
	case 1:
		uses = append(uses, "use std::cell::"+cells[0]+";")
	default:
		uses = append(uses, "use std::cell::{"+strings.Join(cells, ", ")+"};")
	}
	if e.shares["Rc"] {
		uses = append(uses, "use std::rc::Rc;")
	}
	if e.shares["Mutex"] {
		uses = append(uses, "use std::sync::Mutex;")
	}
	return uses
}

func (e *writer) plainCell(t types.Type) bool {
	return !e.needsClone(t) && (is(t, types.IsNumeric|types.IsBoolean) || e.copies(t))
}

func (e *writer) cellKind(t types.Type) string {
	kind := "RefCell"
	if e.plainCell(t) {
		kind = "Cell"
	}
	e.uses(kind)
	return kind
}

func (e *writer) cellRead(sel *ast.SelectorExpr) string {
	if at := e.bound[sel]; at != nil {
		return e.boundName(at)
	}
	if e.plainCell(e.cellField(sel).Type()) {
		return e.expr(sel).method("get").code
	}
	return e.expr(sel).code + "()"
}

func (e *writer) cellWrite(x *ast.SelectorExpr, field *types.Var, op token.Token, right rustExpr, operand ast.Expr) string {
	if t := e.typ(x); op != token.ASSIGN {
		if is(t, types.IsString) {
			right = atom(e.ref(operand))
		}
		right = binary(token.ADD+op-token.ADD_ASSIGN, t, atom(e.cellRead(x)), right, e.TypesInfo.Types[operand].Value)
	}
	method := "replace"
	if e.plainCell(field.Type()) {
		method = "set"
	}
	return e.expr(x).method(method, right.code).code + ";\n"
}

func (e *writer) base(x ast.Expr) rustExpr {
	place := pointee(x)
	if obj := e.object(place); e.shared(obj) {
		return atom(e.name(obj))
	}
	return e.certain(place, e.expr(place))
}

func (e *writer) pointed(x ast.Expr) (string, holding) {
	if address, ok := ast.Unparen(x).(*ast.UnaryExpr); ok && address.Op == token.AND {
		return e.base(address.X).prefixOperand(), holding{form: counted}
	}
	part, held := e.proven(x, e.expr(x))
	return part.code, held
}

func (e *writer) starred(x ast.Expr) string {
	text, held := e.pointed(x)
	return held.stars() + text
}

func (e *writer) lendPointer(x ast.Expr) string {
	text, held := e.pointed(x)
	if held.lent() {
		return text
	}
	return "&" + text
}

func (e *writer) lendRecordItself(x ast.Expr) string {
	text, held := e.pointed(x)
	if address, ok := ast.Unparen(x).(*ast.UnaryExpr); ok && address.Op == token.AND {
		place := pointee(address.X)
		if !e.shared(e.object(place)) && !e.sharedPointer(e.typ(place)) {
			return "&" + text
		}
	}
	if held.form == reference {
		return text
	}
	return "&" + held.stars() + text
}

func (e *writer) lendTo(c *ast.CallExpr, x ast.Expr, to *types.Var) string {
	lend := e.lendPointer
	if choosesType(e.callee(c), to) {
		lend = e.lendRecordItself
	}
	switch {
	case e.TypesInfo.Types[x].IsNil():
		return "None"
	case !e.mayBeNil(to):
		return lend(x)
	case !e.optional(x):
		return "Some(" + lend(x) + ")"
	case e.refers(x):
		return e.expr(x).code
	}
	return e.expr(x).method("as_deref").code
}

func (e *writer) newPointer(x *ast.UnaryExpr) string {
	if e.pointsInside(e.goal[x]) {
		return e.expr(x.X).prefix("&").code
	}
	if _, literal := ast.Unparen(x.X).(*ast.CompositeLit); literal {
		return e.newShared(e.expr(x.X).code)
	}
	if !e.handed[x] || e.owners[e.object(x.X)] {
		return e.base(x.X).method("clone").code
	}
	if e.holding(x.X).form == itself {
		return e.newShared(e.expr(x.X).code)
	}
	return e.newShared(e.value(x.X).code)
}

func (e *writer) handsBack(x ast.Expr) string {
	if !e.sharedPointer(e.typ(x)) {
		return ""
	}
	v, ok := e.object(pointee(x)).(*types.Var)
	if !ok || e.holding(x).form != counted {
		return ""
	}
	if e.handed[ast.Unparen(x)] && !e.owners[v] {
		return ""
	}
	name := e.name(v)
	if at := e.bound[ast.Unparen(x)]; at != nil {
		name = e.boundName(at)
	}
	return e.wrapped(x, name)
}

func (e *writer) sharedDefinition(name, prefix string, t types.Type) string {
	record := t.Underlying().(*types.Struct)
	derives := "Clone, Copy, Default"
	if e.needsClone(t) {
		derives = "Clone, Default"
	}
	if !e.holdsCounted(t) {
		derives += ", PartialEq"
	}
	if e.holdsLock(t) {
		derives = "Default"
	}
	named, _ := types.Unalias(t).(*types.Named)
	links := e.ownLinks(t)
	var fields, methods, replace strings.Builder
	value := e.locks.lockOf(t)
	for f := range record.Fields() {
		if value != nil && f.Origin() != value {
			continue
		}
		access := e.visibility(f)
		if e.fn != nil {
			access = ""
		}
		key, typ := e.name(f), e.held(f)
		if value != nil {
			e.uses("Mutex")
			typ = "Mutex<" + typ + ">"
		}
		if !e.cells[f] {
			fmt.Fprintf(&fields, "%s%s: %s,\n", access, key, typ)
			continue
		}
		reached := access
		if e.onlyRead[f] && !e.plainCell(f.Type()) {
			reached = ""
		}
		fmt.Fprintf(&fields, "%s%s: %s<%s>,\n", reached, key, e.cellKind(f.Type()), typ)
		if e.plainCell(f.Type()) {
			fmt.Fprintf(&replace, "self.%s.set(other.%s.get());\n", key, key)
			continue
		}
		taken := "into_inner"
		if len(links) > 0 {
			taken = "take"
		}
		fmt.Fprintf(&replace, "self.%s.replace(other.%s.%s());\n", key, key, taken)
		if e.used.accessors[f] {
			fmt.Fprintf(&methods, "%sfn %s(&self) -> %s {\n%s\n}\n", access, key, typ, e.cloned(f.Type(), "self."+key+".borrow()", "&*self."+key+".borrow()"))
		}
	}
	if e.used.replaced[named] {
		if methods.Len() > 0 {
			methods.WriteString("\n")
		}
		fmt.Fprintf(&methods, "%sfn replace(&self, other: Self) {\n%s}\n", prefix, replace.String())
	}
	code := "#[derive(" + derives + ")]\n" + prefix + "struct " + name + e.letters(named.TypeParams()) + " {\n" + fields.String() + "}\n"
	if methods.Len() > 0 {
		code += "\nimpl" + e.bounds(named.TypeParams()) + " " + e.rust(named) + " {\n" + methods.String() + "}\n"
	}
	return code + e.unlinking(name, t) + e.branching(name, t)
}
