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
	return ok && fn.Signature().Recv() != nil && l.lentPointer(fn.Signature().Recv().Type())
}

func (l *lending) lendsRecord(fn *types.Func, i int) bool {
	return fn != nil && i < fn.Signature().Params().Len() && l.lentPointer(fn.Signature().Params().At(i).Type())
}

func (j *judge) lentTo(c *ast.CallExpr) []lentPlace {
	fn := j.callee(c)
	if fn == nil {
		return nil
	}
	var all []lentPlace
	if sel, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && j.takesPointer(fn) {
		all = append(all, lentPlace{pointee(sel.X), j.mutable[fn.Signature().Recv()]})
	}
	for i, x := range c.Args {
		if j.lendsRecord(fn, i) {
			all = append(all, lentPlace{pointee(x), j.mutable[fn.Signature().Params().At(i)]})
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
		if root, _ := j.rootOf(one.place); one.mutable && root != nil {
			j.changed(one.place)
		}
		for _, two := range all[i+1:] {
			if (one.mutable || two.mutable) && j.overlap(one.place, two.place) {
				j.no(c, "one call is lent the same record twice and changes it")
			}
		}
	}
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

func (j *judge) joined(x ast.Expr) []ast.Expr {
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

func (e *writer) changeable(v types.Object) string {
	for n := range ast.Preorder(e.fn.Node) {
		c, ok := n.(*ast.CallExpr)
		if !ok {
			continue
		}
		for _, place := range e.changedPlaces(c) {
			if root, _ := e.rootOf(place); root == v {
				return "mut mut "
			}
		}
	}
	return "mut "
}

func (e *writer) holdsReference(x ast.Expr) bool {
	obj, _ := e.object(x).(*types.Var)
	return obj != nil && e.borrowing[obj] || e.borrowed(x) == byRef
}

func (e *writer) lendRecord(x ast.Expr, to *types.Var) string {
	place := pointee(x)
	if e.holdsReference(place) {
		return e.expr(place)
	}
	return e.reference(to) + e.expr(place)
}

func (e *writer) whole(p ast.Expr) string {
	place := pointee(p)
	if e.holdsReference(place) {
		return "(*" + e.expr(place) + ")"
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

func (e *writer) heldArguments(c *ast.CallExpr) (string, string) {
	args := e.argumentList(c)
	fn := e.callee(c)
	var changed []ast.Expr
	receiver := 0
	if sel, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && e.takesPointer(fn) && e.mutable[fn.Signature().Recv()] {
		changed = append(changed, pointee(sel.X))
		receiver = 1
	}
	var before strings.Builder
	for i, x := range c.Args {
		if e.lendsRecord(fn, i) {
			if e.mutable[fn.Signature().Params().At(i)] {
				changed = append(changed, pointee(x))
			}
			continue
		}
		for k, place := range changed {
			held := e.readsRootOf(x, place)
			if k < receiver {
				held = false
				for _, inner := range e.changesWithin(x) {
					held = held || e.overlap(inner, place)
				}
			}
			if held {
				name := e.temp("value")
				before.WriteString("let " + name + " = " + args[i] + ";\n")
				args[i] = name
				break
			}
		}
	}
	return before.String(), strings.Join(args, ", ")
}
