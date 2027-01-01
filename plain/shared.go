package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"slices"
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
	return t != nil && j.reader.recordPointer(t) && !j.lentPointer(t) && !j.records[pointedRecord(t)]
}

func (j *judge) lendsShared(to *types.Var) bool {
	return to != nil && j.sharedPointer(to.Type()) && j.form(to) == lentForm
}

func (j *judge) holdsCounted(t types.Type) bool {
	if j.sharedPointer(t) {
		return true
	}
	switch v := t.Underlying().(type) {
	case *types.Slice:
		return j.holdsCounted(v.Elem())
	case *types.Array:
		return j.holdsCounted(v.Elem())
	case *types.Struct:
		for f := range v.Fields() {
			if j.holdsCounted(f.Type()) {
				return true
			}
		}
	}
	return false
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
		j.no(at, "a pointer comes from a place no rule follows, or leads both to a record of its own and into another")
	case borrowedForm:
		j.no(at, "the address of a record inside another is kept")
	case lentForm, countedForm:
	}
	if j.absent[v] {
		j.no(at, "a shared pointer may be nil")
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
		if j.owners[j.TypesInfo.Uses[v]] {
			return true
		}
	}
	c, ok := j.parents[j.reader.outer(x)].(*ast.CallExpr)
	return ok && j.lendsShared(j.parameter(c, x)) && !j.throughCell(x.X)
}

func (j *judge) comparesShared(x *ast.BinaryExpr) {
	if j.TypesInfo.Types[x.X].IsNil() && j.sharedPointer(j.TypesInfo.TypeOf(x.Y)) || j.TypesInfo.Types[x.Y].IsNil() && j.sharedPointer(j.TypesInfo.TypeOf(x.X)) {
		j.no(x, "a shared pointer may be nil")
	}
	if t := j.TypesInfo.TypeOf(x.X); !j.sharedPointer(t) && j.holdsCounted(t) {
		j.no(x, "two records that hold pointers are compared")
	}
}

func (j *judge) methodOfShared(sel *ast.SelectorExpr) bool {
	pick := j.TypesInfo.Selections[sel]
	return pick != nil && pick.Kind() == types.MethodExpr && j.sharedPointer(pick.Obj().(*types.Func).Signature().Recv().Type())
}

func knownVariables(p *packages.Package) map[types.Object]bool {
	known := map[types.Object]bool{}
	for _, obj := range p.TypesInfo.Defs {
		known[obj] = true
	}
	return known
}

func (j *judge) adopt(known map[types.Object]bool) {
	s := &sharer{j.reader, j.sharing, j.TypesInfo}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			set, ok := n.(*ast.AssignStmt)
			if !ok || set.Tok != token.DEFINE {
				continue
			}
			if slices.ContainsFunc(set.Lhs, func(x ast.Expr) bool {
				v := j.TypesInfo.Defs[x.(*ast.Ident)]
				return v != nil && !known[v]
			}) {
				s.several(set.Lhs, set.Rhs)
			}
		}
	}
	j.spreadAbsence()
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
					if v.Tok == token.ASSIGN {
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

func (j *judge) marksReplaced(x ast.Expr) {
	x = ast.Unparen(x)
	_, star := x.(*ast.StarExpr)
	if star && j.sharedPointer(j.TypesInfo.TypeOf(x.(*ast.StarExpr).X)) || j.owners[j.object(x)] {
		if n, ok := types.Unalias(j.TypesInfo.TypeOf(x)).(*types.Named); ok {
			j.used.replaced[n] = true
		}
	}
}

func (e *writer) uses(names ...string) {
	for _, name := range names {
		e.shares[name] = true
	}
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
	if e.plainCell(e.typ(sel)) {
		return e.expr(sel) + ".get()"
	}
	return e.expr(sel) + "()"
}

func (e *writer) cellWrite(x *ast.SelectorExpr, field *types.Var, op token.Token, right string, operand ast.Expr) string {
	t := field.Type()
	if op != token.ASSIGN {
		if is(t, types.IsString) {
			right = e.ref(operand)
		}
		right = binary(token.ADD+op-token.ADD_ASSIGN, t, e.cellRead(x), right, e.TypesInfo.Types[operand].Value)
	}
	method := ".replace("
	if e.plainCell(t) {
		method = ".set("
	}
	return e.expr(x) + method + right + ");\n"
}

func (e *writer) base(x ast.Expr) string {
	place := pointee(x)
	if obj := e.object(place); e.shared(obj) {
		return e.name(obj)
	}
	return e.expr(place)
}

func (e *writer) pointed(x ast.Expr) string {
	if address, ok := ast.Unparen(x).(*ast.UnaryExpr); ok && address.Op == token.AND {
		return e.base(address.X)
	}
	return e.expr(x)
}

func (e *writer) lendPointer(x ast.Expr) string {
	if v, ok := e.object(x).(*types.Var); ok && (e.lendsShared(v) || e.borrows[v] == byRef) {
		return e.name(v)
	}
	return "&" + e.pointed(x)
}

func (e *writer) newPointer(x *ast.UnaryExpr) string {
	e.uses("Rc")
	if _, literal := ast.Unparen(x.X).(*ast.CompositeLit); literal {
		return "Rc::new(" + e.expr(x.X) + ")"
	}
	return e.base(x.X) + ".clone()"
}

func (e *writer) handsBack(x ast.Expr) string {
	if !e.sharedPointer(e.typ(x)) {
		return ""
	}
	v, ok := e.object(pointee(x)).(*types.Var)
	if !ok || e.borrows[v] != owned || e.sharedPointer(v.Type()) && e.form(v) != countedForm {
		return ""
	}
	return e.name(v)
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
	named, _ := types.Unalias(t).(*types.Named)
	var fields, methods, replace strings.Builder
	for f := range record.Fields() {
		access := e.visibility(f)
		if e.fn != nil {
			access = ""
		}
		key, typ := e.name(f), e.rust(f.Type())
		if !e.cells[f] {
			fmt.Fprintf(&fields, "%s%s: %s,\n", access, key, typ)
			continue
		}
		fmt.Fprintf(&fields, "%s%s: %s<%s>,\n", access, key, e.cellKind(f.Type()), typ)
		if e.plainCell(f.Type()) {
			fmt.Fprintf(&replace, "self.%s.set(other.%s.get());\n", key, key)
			continue
		}
		fmt.Fprintf(&replace, "self.%s.replace(other.%s.into_inner());\n", key, key)
		if e.used.accessors[f] {
			fmt.Fprintf(&methods, "%sfn %s(&self) -> %s {\nself.%s.borrow().clone()\n}\n", access, key, typ, key)
		}
	}
	if e.used.replaced[named] {
		if methods.Len() > 0 {
			methods.WriteString("\n")
		}
		fmt.Fprintf(&methods, "%sfn replace(&self, other: Self) {\n%s}\n", prefix, replace.String())
	}
	code := "#[derive(" + derives + ")]\n" + prefix + "struct " + name + " {\n" + fields.String() + "}\n"
	if methods.Len() > 0 {
		code += "\nimpl " + name + " {\n" + methods.String() + "}\n"
	}
	return code
}
