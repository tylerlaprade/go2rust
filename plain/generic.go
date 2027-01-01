package plain

import (
	"go/ast"
	"go/constant"
	"go/types"
	"slices"
	"strings"
)

func declared(obj types.Object) types.Object {
	switch v := obj.(type) {
	case *types.Var:
		return v.Origin()
	case *types.Func:
		return v.Origin()
	}
	return obj
}

func declaredType(t types.Type) types.Type {
	if n, ok := types.Unalias(t).(*types.Named); ok {
		return n.Origin()
	}
	return t
}

func isTypeParameter(t types.Type) bool {
	_, ok := types.Unalias(t).(*types.TypeParam)
	return ok
}

func calledName(c *ast.CallExpr) ast.Expr {
	x := ast.Unparen(c.Fun)
	switch v := x.(type) {
	case *ast.IndexExpr:
		return ast.Unparen(v.X)
	case *ast.IndexListExpr:
		return ast.Unparen(v.X)
	}
	return x
}

func (j *judge) fillsIn(t types.Type) bool {
	if isTypeParameter(t) {
		return true
	}
	return j.simple(t) && !long(t) && j.textOf(t) == nil && (open(t) || j.size(t) > 0)
}

func (j *judge) typeParameters(list *ast.FieldList) {
	if list == nil {
		return
	}
	for _, f := range list.List {
		for _, name := range f.Names {
			if name.Name == "_" {
				j.no(name, "a type parameter has no name")
			}
		}
		j.handles[f.Type] = true
		if limit := types.Unalias(j.TypesInfo.TypeOf(f.Type)); limit != types.Universe.Lookup("comparable").Type() && !types.Identical(limit, types.Universe.Lookup("any").Type()) {
			j.no(f.Type, "a type parameter is limited to some types")
		}
	}
}

func (j *judge) checkInstances() {
	for id, made := range j.TypesInfo.Instances {
		params := typeParameters(j.TypesInfo.Uses[id])
		for i := range made.TypeArgs.Len() {
			t := made.TypeArgs.At(i)
			switch {
			case !j.fillsIn(t):
				j.no(id, "no rule covers "+t.String()+" in place of a type parameter")
			case comparesValues(params.At(i)) && j.holdsCounted(t):
				j.no(id, "two records that hold pointers are compared")
			}
		}
	}
}

func typeParameters(obj types.Object) *types.TypeParamList {
	switch v := obj.(type) {
	case *types.Func:
		return v.Signature().TypeParams()
	case *types.TypeName:
		if n, ok := v.Type().(*types.Named); ok {
			return n.Origin().TypeParams()
		}
	}
	return nil
}

func comparesValues(p *types.TypeParam) bool {
	return types.Unalias(p.Constraint()) == types.Universe.Lookup("comparable").Type()
}

func (e *writer) letters(params *types.TypeParamList) string {
	return e.listed(params, func(*types.TypeParam) string { return "" })
}

func (e *writer) bounds(params *types.TypeParamList) string {
	return e.listed(params, func(p *types.TypeParam) string {
		if comparesValues(p) {
			return ": Clone + Default + PartialEq"
		}
		return ": Clone + Default"
	})
}

func (e *writer) listed(params *types.TypeParamList, bound func(*types.TypeParam) string) string {
	var all []string
	for p := range params.TypeParams() {
		all = append(all, e.name(p.Obj())+bound(p))
	}
	if len(all) == 0 {
		return ""
	}
	return "<" + strings.Join(all, ", ") + ">"
}

func (e *writer) filledIn(args *types.TypeList) string {
	var all []string
	for t := range args.Types() {
		all = append(all, e.rust(t))
	}
	if len(all) == 0 {
		return ""
	}
	return "<" + strings.Join(all, ", ") + ">"
}

func (e *writer) typePath(t types.Type) string {
	if n, ok := types.Unalias(t).(*types.Named); ok {
		return e.name(n.Obj())
	}
	return e.rust(t)
}

func (e *writer) literalPath(x *ast.CompositeLit, t types.Type) string {
	n, ok := types.Unalias(t).(*types.Named)
	if !ok || n.TypeArgs().Len() == 0 {
		return e.rust(t)
	}
	var at ast.Expr = x
	if address, ok := e.parents[at].(*ast.UnaryExpr); ok {
		at = address
	}
	if _, back := e.parents[at].(*ast.ReturnStmt); back {
		return e.name(n.Obj())
	}
	return e.name(n.Obj()) + "::" + e.filledIn(n.TypeArgs())
}

func (e *writer) chosenTypes(c *ast.CallExpr) string {
	id, _ := calledName(c).(*ast.Ident)
	if sel, ok := calledName(c).(*ast.SelectorExpr); ok {
		id = sel.Sel
	}
	made, ok := e.TypesInfo.Instances[id]
	if !ok || calledName(c) == ast.Unparen(c.Fun) && !slices.ContainsFunc(c.Args, e.writesNumber) {
		return ""
	}
	return "::" + e.filledIn(made.TypeArgs)
}

func (e *writer) writesNumber(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		if part, ok := n.(ast.Expr); ok {
			if v := e.TypesInfo.Types[part].Value; v != nil && v.Kind() != constant.String && v.Kind() != constant.Bool {
				return true
			}
		}
	}
	return false
}

func open(t types.Type) bool {
	switch v := types.Unalias(t).(type) {
	case *types.TypeParam:
		return true
	case *types.Named:
		for arg := range v.TypeArgs().Types() {
			if open(arg) {
				return true
			}
		}
		return v.TypeArgs().Len() == 0 && v.TypeParams().Len() > 0
	case *types.Struct:
		for f := range v.Fields() {
			if open(f.Type()) {
				return true
			}
		}
	case interface{ Elem() types.Type }:
		return open(v.Elem())
	}
	return false
}

func (j *judge) size(t types.Type) int64 {
	if open(t) {
		return 0
	}
	return j.TypesSizes.Sizeof(t)
}

func (j *judge) genericRecord(spec *ast.TypeSpec) {
	if spec.TypeParams == nil {
		return
	}
	record, ok := spec.Type.(*ast.StructType)
	if !ok {
		j.no(spec, "a type with type parameters isn't a record")
		return
	}
	named := j.TypesInfo.Defs[spec.Name].Type().(*types.Named)
	for p := range named.TypeParams().TypeParams() {
		if !slices.ContainsFunc(record.Fields.List, func(f *ast.Field) bool { return holds(j.TypesInfo.TypeOf(f.Type), p, named) }) {
			j.no(spec, "a record doesn't hold its type parameter")
		}
	}
}

func holds(t types.Type, p *types.TypeParam, within *types.Named) bool {
	switch v := types.Unalias(t).(type) {
	case *types.TypeParam:
		return v == p
	case *types.Named:
		if v.Origin() == within {
			return false
		}
		for arg := range v.TypeArgs().Types() {
			if holds(arg, p, within) {
				return true
			}
		}
	case *types.Map:
		return holds(v.Key(), p, within) || holds(v.Elem(), p, within)
	case interface{ Elem() types.Type }:
		return holds(v.Elem(), p, within)
	}
	return false
}
