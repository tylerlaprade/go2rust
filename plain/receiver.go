package plain

import (
	"go/ast"
	"go/types"
	"slices"
)

var (
	rustsOnValues = []string{"clone", "clone_from", "clone_into", "eq", "into", "ne", "to_owned", "try_into"}
	rustsOnShared = []string{"as_ref", "drop"}
	rustsOnGuards = []string{"drop"}
)

func receiverType(fn *types.Func) types.Type {
	t := types.Unalias(fn.Signature().Recv().Type())
	if p, ok := t.(*types.Pointer); ok {
		return p.Elem()
	}
	return t
}

func (j *judge) hiddenByRust(call *ast.SelectorExpr, fn *types.Func) bool {
	name := unmarked(j.rustName(fn))
	if place, ok := pointee(call.X).(*ast.SelectorExpr); ok && j.locks.through[place] != nil && slices.Contains(rustsOnGuards, name) {
		return true
	}
	return slices.Contains(rustsOnValues, name) || slices.Contains(rustsOnShared, name) && j.sharedPointer(types.NewPointer(receiverType(fn)))
}

type receiver struct {
	place rustExpr
	exact string
}

func (e *writer) receiverOf(c *ast.CallExpr, f *ast.SelectorExpr) receiver {
	fn, sel := e.callee(c), e.TypesInfo.Selections[f]
	recv, t := fn.Signature().Recv(), receiverType(fn)
	path := sel.Index()[:len(sel.Index())-1]
	place := pointee(f.X)
	value, held := e.proven(place, e.expr(place))
	if obj := e.object(place); e.shared(obj) {
		value, held = atom(e.name(obj)), holding{form: counted}
	}
	if len(path) > 0 {
		value, held = atom(e.fields(value.postfix(), sel.Recv(), path)), holding{}
	}
	lent := value.prefix("&").code
	switch {
	case held.form == guarded:
		lent = value.prefix("&*").code
	case held.lent():
		lent = value.code
	}
	switch {
	case namedRows(t):
		if v, ok := e.object(place).(*types.Var); ok && v.Kind() == types.RecvVar {
			return receiver{value, value.code}
		}
		return receiver{value, value.prefix(e.reference(recv)).code}
	case e.record(t):
		record := e.value(f.X)
		return receiver{record, record.code}
	case e.takesPointer(fn):
		if e.mutable[recv] && e.throughMap(place) {
			value = atom(e.changedPlace(place))
			return receiver{value, value.prefix(e.reference(recv)).code}
		}
		if held.form != reference {
			lent = value.prefix(e.reference(recv)).code
		}
		if held.form == guarded {
			lent = value.prefix(e.reference(recv) + "*").code
		}
		return receiver{value, lent}
	case e.lendsShared(recv) || e.sharedPointer(recv.Type()) && e.pointsInside(recv):
		return receiver{value, lent}
	case e.sharedPointer(recv.Type()):
		if !held.passing {
			value = value.method("clone")
		}
		return receiver{value, value.code}
	case e.textOf(t) != nil && e.textOf(t).built, e.lent[recv] && !e.changesDuring(c, f.X):
		return receiver{value, lent}
	}
	whole, ref := value, value.prefix("&").code
	switch held.form {
	case itself, fixed:
	case reference:
		ref = value.code
	case counted, lentCounted, guarded:
		whole = value.prefix(held.stars())
		ref = whole.prefix("&").code
	}
	switch {
	case !e.clone(t):
		exact := value.code
		if held.stars() != "" {
			exact = value.prefix(held.stars()).code
		}
		return receiver{value, exact}
	case !held.passing || held.form == counted:
		whole = atom(e.cloned(t, whole.postfix(), ref))
	}
	if e.lent[recv] {
		return receiver{whole, whole.prefix("&").code}
	}
	return receiver{whole, whole.code}
}
