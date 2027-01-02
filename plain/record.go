package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"strings"

	"go2rust/facts"
)

const cellImports = "use std::{cell::Cell, rc::Rc};"

type recordPlan struct {
	records     map[*types.Named]bool
	projections map[*types.Var]bool
	owners      map[types.Object]bool
}

func (j *judge) planRecords() {
	j.recordPlan = recordPlan{records: map[*types.Named]bool{}, projections: map[*types.Var]bool{}, owners: map[types.Object]bool{}}
	j.findRecords(true)
	j.findRecords(false)
	for record := range j.records {
		for f := range record.Underlying().(*types.Struct).Fields() {
			delete(j.cells, f)
		}
	}
	j.planHolders()
}

func (j *judge) findRecords(projected bool) {
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			u, ok := n.(*ast.UnaryExpr)
			if !ok || u.Op != token.AND {
				continue
			}
			x := ast.Unparen(u.X)
			var field *types.Var
			if sel, ok := x.(*ast.SelectorExpr); ok {
				pick := j.TypesInfo.Selections[sel]
				if pick == nil || pick.Kind() != types.FieldVal || len(pick.Index()) != 1 {
					continue
				}
				field = pick.Obj().(*types.Var)
				x = ast.Unparen(sel.X)
			}
			id, ok := x.(*ast.Ident)
			if !ok {
				continue
			}
			obj, ok := j.TypesInfo.Uses[id].(*types.Var)
			if !ok || obj.Parent() == j.Types.Scope() {
				continue
			}
			t := obj.Type()
			ptr, indirect := t.(*types.Pointer)
			if indirect {
				if field == nil {
					continue
				}
				t = ptr.Elem()
			}
			typ, ok := t.(*types.Named)
			if !ok || typ.Obj().Pkg() != j.Types || typ.Obj().Parent() != j.Types.Scope() {
				continue
			}
			rec, ok := typ.Underlying().(*types.Struct)
			if !ok || rec.NumFields() == 0 || j.lentPointer(types.NewPointer(typ)) || j.standing[typ.Origin()] {
				continue
			}
			scalar := true
			for f := range rec.Fields() {
				if f.Name() == "_" || !types.Identical(f.Type(), types.Typ[types.Int]) {
					scalar = false
				}
			}
			if !scalar || projected && field == nil || !projected && !j.records[typ] {
				continue
			}
			j.records[typ] = true
			if !indirect {
				j.owners[obj] = true
			}
			if field != nil {
				j.projections[field] = true
			}
		}
	}
}

func (j *judge) record(t types.Type) bool {
	if p, ok := t.(*types.Pointer); ok {
		t = p.Elem()
	}
	r, ok := t.(*types.Named)
	return ok && j.records[r]
}

func (j *judge) pointer(t types.Type) bool {
	p, ok := t.(*types.Pointer)
	return ok && (j.lentPointer(t) || j.sharedPointer(t) || j.record(t) || (j.elementPointers || len(j.projections) > 0) && types.Identical(p.Elem(), types.Typ[types.Int]))
}

func (j *judge) projectedField(v *ast.SelectorExpr) *types.Var {
	sel := j.TypesInfo.Selections[v]
	if sel == nil || len(sel.Index()) != 1 || !j.record(sel.Recv()) {
		return nil
	}
	field, _ := sel.Obj().(*types.Var)
	return field
}

func (j *judge) address(x ast.Expr) bool {
	switch v := ast.Unparen(x).(type) {
	case *ast.IndexExpr:
		return j.view(v.X)
	case *ast.Ident:
		return j.owners[j.TypesInfo.Uses[v]]
	case *ast.SelectorExpr:
		if _, ok := ast.Unparen(v.X).(*ast.Ident); ok {
			return j.projections[j.projectedField(v)]
		}
	}
	return false
}

func (e *writer) shared(v types.Object) bool {
	obj, ok := v.(*types.Var)
	return ok && e.owners[obj] && e.ShapeOf(obj) == facts.Shared
}

func (e *writer) cell(field *types.Var, s string) string {
	value := "Cell::new(" + s + ")"
	if e.projections[field] {
		return "Rc::new(" + value + ")"
	}
	return value
}

func (e *writer) recordDefinition(name, prefix string, t *types.Struct) string {
	e.helpers["cells"] = cellImports
	var fields, copy, replace strings.Builder
	derives, sharing := "Clone, Default, PartialEq", false
	for f := range t.Fields() {
		key := e.name(f)
		storage := "Cell<isize>"
		if e.projections[f] {
			storage = "Rc<Cell<isize>>"
			derives, sharing = "Default, PartialEq", true
		}
		fmt.Fprintf(&fields, "%s%s: %s,\n", e.visibility(f), key, storage)
		fmt.Fprintf(&copy, "%s: %s,\n", key, e.cell(f, "self."+key+".get()"))
		fmt.Fprintf(&replace, "self.%s.set(other.%s.get());\n", key, key)
	}
	clone := ""
	if sharing {
		clone = "impl Clone for " + name + " {\nfn clone(&self) -> Self {\nSelf {\n" + copy.String() + "}\n}\n}\n"
	}
	return "#[derive(" + derives + ")]\n" + prefix + "struct " + name + " {\n" + fields.String() + "}\n" + clone + "impl " + name + " {\nfn replace(&self, other: Self) {\n" + replace.String() + "}\n}\n"
}

func (e *writer) recordPlace(v *ast.SelectorExpr) string {
	owner := ast.Unparen(v.X)
	if star, ok := owner.(*ast.StarExpr); ok {
		owner = ast.Unparen(star.X)
	}
	base := e.expr(owner).code
	if obj := e.object(owner); e.shared(obj) {
		base = e.name(obj)
	}
	return base + "." + e.name(e.projectedField(v))
}

func (e *writer) recordWrite(x ast.Expr, op token.Token, right rustExpr, operand ast.Expr) string {
	var cell, pre string
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		if obj := e.TypesInfo.Uses[v]; e.shared(obj) {
			return e.name(obj) + ".replace(" + right.code + ");\n"
		}
	case *ast.IndexExpr:
		if e.view(v.X) {
			cell = e.expr(v.X).at(e.index(v.Index)).code
			if op != token.ASSIGN && e.TypesInfo.Types[v.Index].Value == nil {
				tmp := e.temp("cell", "slot")
				pre = "let " + tmp + " = &" + cell + ";\n"
				cell = tmp
			}
		}
	case *ast.StarExpr:
		if e.lentPointer(e.typ(v.X)) {
			return ""
		}
		cell = e.expr(v.X).code
		if e.sharedPointer(e.typ(v.X)) {
			place, _ := e.pointed(v.X)
			return place + ".replace(" + right.code + ");\n"
		}
		if e.record(e.typ(x)) {
			return cell + ".replace(" + right.code + ");\n"
		}
	case *ast.SelectorExpr:
		if field := e.cellField(v); field != nil {
			return e.cellWrite(v, field, op, right, operand)
		}
		if e.projectedField(v) != nil {
			cell = e.recordPlace(v)
		}
	}
	if cell == "" {
		return ""
	}
	if op != token.ASSIGN {
		right = binary(token.ADD+op-token.ADD_ASSIGN, types.Typ[types.Int], atom(cell+".get()"), right, e.TypesInfo.Types[operand].Value)
	}
	return pre + cell + ".set(" + right.code + ");\n"
}

func (j *judge) addressedPlace(x ast.Expr) bool {
	switch v := ast.Unparen(x).(type) {
	case *ast.IndexExpr:
		return j.view(v.X)
	case *ast.SelectorExpr:
		return j.projectedField(v) != nil || j.cellField(v) != nil
	case *ast.StarExpr:
		return j.pointer(j.TypesInfo.TypeOf(v.X))
	}
	return false
}
