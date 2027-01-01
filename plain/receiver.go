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
	place, exact string
}

func (e *writer) receiverOf(c *ast.CallExpr, f *ast.SelectorExpr) receiver {
	fn, sel := e.callee(c), e.TypesInfo.Selections[f]
	recv, t := fn.Signature().Recv(), receiverType(fn)
	path := sel.Index()[:len(sel.Index())-1]
	place := pointee(f.X)
	value, held := e.proven(place, e.expr(place))
	if obj := e.object(place); e.shared(obj) {
		value, held = e.name(obj), holding{form: counted}
	}
	if len(path) > 0 {
		value, held = e.fields(value, sel.Recv(), path), holding{}
	}
	lent := "&" + value
	switch {
	case held.form == guarded:
		lent = "&*" + value
	case held.lent():
		lent = value
	}
	switch {
	case e.record(t):
		return receiver{e.value(f.X), e.value(f.X)}
	case e.takesPointer(fn):
		if e.mutable[recv] && e.throughMap(place) {
			value = e.changedPlace(place)
			return receiver{value, e.reference(recv) + value}
		}
		if held.form != reference {
			lent = e.reference(recv) + value
		}
		if held.form == guarded {
			lent = e.reference(recv) + "*" + value
		}
		return receiver{value, lent}
	case e.lendsShared(recv) || e.sharedPointer(recv.Type()) && e.pointsInside(recv):
		return receiver{value, lent}
	case e.sharedPointer(recv.Type()):
		if !held.passing {
			value += ".clone()"
		}
		return receiver{value, value}
	case e.textOf(t) != nil && e.textOf(t).built, e.lent[recv] && !e.changesDuring(c, f.X):
		return receiver{value, lent}
	}
	whole, ref := value, "&"+value
	switch held.form {
	case itself, fixed:
	case reference:
		ref = value
	case counted, lentCounted, guarded:
		whole, ref = "("+held.stars()+value+")", "&"+held.stars()+value
	}
	switch {
	case !e.clone(t):
		return receiver{value, held.stars() + value}
	case !held.passing || held.form == counted:
		whole = e.cloned(t, whole, ref)
	}
	if e.lent[recv] {
		return receiver{whole, "&" + whole}
	}
	return receiver{whole, whole}
}
