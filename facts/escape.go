package facts

import (
	"go/ast"
	"go/token"
	"go/types"
)

// Keeps tells, for a function, which of its pointer parameters it may
// keep beyond its call: the receiver first, for a method, then the
// parameters in order. A pointer a function does not keep may point to
// a variable of its caller's frame; one it keeps must point to memory
// that outlives the frame (translation_rules.md 1.2). A nil result, or a
// nil Keeps, means every pointer may be kept: a function of the native
// tier, a function value, an interface's method.
type Keeps func(fn *types.Func) []bool

// ParamKeeps works out Keeps for the functions a package declares, from
// their bodies and imported, Keeps for the functions of the packages it
// imports: a pointer parameter is kept when the function stores it,
// returns it, converts it, captures it in a function literal, defers or
// starts a goroutine with it, or passes it to a parameter that is kept,
// its own included, worked out to a fixed point over the package.
func ParamKeeps(info *types.Info, files []*ast.File, imported Keeps) map[*types.Func][]bool {
	type decl struct {
		fn     *types.Func
		params []*types.Var
		body   *ast.BlockStmt
	}
	var decls []decl
	table := map[*types.Func][]bool{}
	for _, file := range files {
		for _, d := range file.Decls {
			fd, ok := d.(*ast.FuncDecl)
			if !ok || fd.Body == nil {
				continue
			}
			fn, ok := info.Defs[fd.Name].(*types.Func)
			if !ok {
				continue
			}
			var params []*types.Var
			sig := fn.Type().(*types.Signature)
			if r := sig.Recv(); r != nil {
				params = append(params, r)
			}
			for i := 0; i < sig.Params().Len(); i++ {
				params = append(params, sig.Params().At(i))
			}
			decls = append(decls, decl{fn, params, fd.Body})
			table[fn] = make([]bool, len(params))
		}
	}
	keeps := func(fn *types.Func) []bool {
		if k, ok := table[fn.Origin()]; ok {
			return k
		}
		if imported == nil {
			return nil
		}
		return imported(fn.Origin())
	}
	parents := parentsOf(files)
	fl := &flow{info: info, parents: parents, keeps: keeps}
	// Optimistic at first: no parameter kept. A pass marks the ones a
	// body keeps under what is known so far, until none changes.
	for changed := true; changed; {
		changed = false
		for _, d := range decls {
			k := table[d.fn]
			for i, p := range d.params {
				if k[i] || !isPointerParam(p) {
					continue
				}
				if fl.paramKept(p, d.body) {
					k[i] = true
					changed = true
				}
			}
		}
	}
	return table
}

func isPointerParam(v *types.Var) bool {
	if v == nil || v.Name() == "" || v.Name() == "_" {
		return false
	}
	_, ok := v.Type().Underlying().(*types.Pointer)
	return ok
}

// parentsOf maps each node of the files to the node it is in.
func parentsOf(files []*ast.File) map[ast.Node]ast.Node {
	parents := map[ast.Node]ast.Node{}
	for _, file := range files {
		var stack []ast.Node
		ast.Inspect(file, func(n ast.Node) bool {
			if n == nil {
				stack = stack[:len(stack)-1]
				return true
			}
			if len(stack) > 0 {
				parents[n] = stack[len(stack)-1]
			}
			stack = append(stack, n)
			return true
		})
	}
	return parents
}

// flow follows where a pointer goes within a function.
type flow struct {
	info    *types.Info
	parents map[ast.Node]ast.Node
	keeps   Keeps
	// beforeReturn is set for a pointer parameter: a call deferred with
	// it runs before the function returns, while what it points to is
	// alive. A variable of the function's own is not, as its deferred
	// calls run after the body that declares it.
	beforeReturn bool
}

// paramKept reports whether a function body may keep its parameter p
// beyond its call.
func (fl *flow) paramKept(p *types.Var, body *ast.BlockStmt) bool {
	pf := *fl
	pf.beforeReturn = true
	fl = &pf
	kept := false
	ast.Inspect(body, func(n ast.Node) bool {
		if kept {
			return false
		}
		switch n := n.(type) {
		case *ast.FuncLit:
			if call, ok := fl.parent(n).(*ast.CallExpr); ok && fl.child(call.Fun) == fl.child(n) && fl.callsNow(call) {
				// A literal called where it is, or deferred: its uses of
				// p are the function's own.
				return true
			}
			// A literal that uses p captures it, and may outlive the call.
			ast.Inspect(n.Body, func(m ast.Node) bool {
				if id, ok := m.(*ast.Ident); ok && fl.info.Uses[id] == p {
					kept = true
				}
				return !kept
			})
			return false
		case *ast.Ident:
			if fl.info.Uses[n] == p && !fl.pointerStays(n) {
				kept = true
			}
		}
		return true
	})
	return kept
}

// parent is the node around n, past parentheses.
func (fl *flow) parent(n ast.Node) ast.Node {
	p := fl.parents[n]
	for {
		pe, ok := p.(*ast.ParenExpr)
		if !ok {
			return p
		}
		n, p = pe, fl.parents[pe]
	}
}

// child is n's outermost parenthesized form: the expression its parent
// holds.
func (fl *flow) child(n ast.Expr) ast.Expr {
	for {
		pe, ok := fl.parents[n].(*ast.ParenExpr)
		if !ok {
			return n
		}
		n = pe
	}
}

// pointerStays reports whether the pointer value x, a pointer parameter
// or the address of a variable, cannot outlive the function x is in
// through how x is used: dereferenced, compared, the receiver of a
// method or the argument of a function that does not keep it, or the
// address of a part of what it points to that stays as well.
func (fl *flow) pointerStays(x ast.Expr) bool {
	x = fl.child(x)
	switch p := fl.parent(x).(type) {
	case *ast.SelectorExpr:
		sel := fl.info.Selections[p]
		if sel == nil {
			return false
		}
		switch sel.Kind() {
		case types.FieldVal:
			return fl.locationStays(p)
		case types.MethodVal:
			return fl.receiverStays(p, sel)
		}
		return false
	case *ast.StarExpr:
		return fl.locationStays(p)
	case *ast.IndexExpr:
		if p.X == x {
			if _, ok := underPointerArray(fl.info.TypeOf(x)); ok {
				return fl.locationStays(p)
			}
		}
		return false
	case *ast.CallExpr:
		if tv, ok := fl.info.Types[p.Fun]; ok && tv.IsType() {
			// A conversion to another pointer type: the same pointer.
			if _, ok := tv.Type.Underlying().(*types.Pointer); ok {
				return fl.pointerStays(p)
			}
			return false
		}
		for i, a := range p.Args {
			if a == x {
				return fl.argStays(p, i)
			}
		}
		return false
	case *ast.BinaryExpr:
		return p.Op == token.EQL || p.Op == token.NEQ
	case *ast.RangeStmt:
		// A range over a pointer to an array copies each element out.
		_, ok := underPointerArray(fl.info.TypeOf(x))
		return ok && p.X == x
	}
	return false
}

func underPointerArray(t types.Type) (*types.Array, bool) {
	if t == nil {
		return nil, false
	}
	pt, ok := t.Underlying().(*types.Pointer)
	if !ok {
		return nil, false
	}
	a, ok := pt.Elem().Underlying().(*types.Array)
	return a, ok
}

// locationStays reports whether the address of l, a variable or a part
// of what a pointer points to, cannot outlive the function l is in: l
// is read or assigned as a value, or its address is taken where it
// stays (pointerStays), as the receiver of a pointer method too.
func (fl *flow) locationStays(l ast.Expr) bool {
	l = fl.child(l)
	lt := fl.info.TypeOf(l)
	_, lIsPtr := lt.Underlying().(*types.Pointer)
	switch p := fl.parent(l).(type) {
	case *ast.UnaryExpr:
		if p.Op == token.AND {
			return fl.pointerStays(p)
		}
		return true
	case *ast.SelectorExpr:
		if p.X != l {
			return true
		}
		sel := fl.info.Selections[p]
		if sel == nil || lIsPtr {
			// Through the pointer l holds: not l's own memory.
			return true
		}
		switch sel.Kind() {
		case types.FieldVal:
			return fl.locationStays(p)
		case types.MethodVal:
			if _, ptrRecv := sel.Obj().Type().(*types.Signature).Recv().Type().(*types.Pointer); ptrRecv || len(sel.Index()) > 1 {
				return fl.receiverStays(p, sel)
			}
			return true
		}
		return true
	case *ast.IndexExpr:
		if p.X == l {
			if _, ok := lt.Underlying().(*types.Array); ok {
				return fl.locationStays(p)
			}
		}
		return true
	case *ast.SliceExpr:
		if p.X == l {
			if _, ok := lt.Underlying().(*types.Array); ok {
				// A slice of an array shares its memory.
				return false
			}
		}
		return true
	case *ast.RangeStmt:
		return true
	}
	// Any other use reads or writes l's value.
	return true
}

// receiverStays reports whether a method selection, whose receiver is a
// pointer that must stay, keeps it: it is called at once, not deferred
// or started as a goroutine, and the method does not keep its receiver.
// A method promoted from an embedded interface does not get the pointer.
func (fl *flow) receiverStays(s *ast.SelectorExpr, sel *types.Selection) bool {
	m, ok := sel.Obj().(*types.Func)
	if !ok {
		return false
	}
	call, ok := fl.parent(s).(*ast.CallExpr)
	if !ok || fl.child(call.Fun) != fl.child(s) {
		// A method value: a function holding its receiver.
		return false
	}
	if !fl.callsNow(call) {
		return false
	}
	recv := m.Type().(*types.Signature).Recv()
	if recv != nil {
		if _, isIface := recv.Type().Underlying().(*types.Interface); isIface {
			return false
		}
	}
	k := fl.keeps(m)
	return k != nil && len(k) > 0 && !k[0]
}

// callsNow reports a call made while the pointers it gets are alive:
// where it is written, or deferred for a pointer parameter
// (beforeReturn); not one a go statement starts.
func (fl *flow) callsNow(call *ast.CallExpr) bool {
	switch fl.parent(call).(type) {
	case *ast.DeferStmt:
		return fl.beforeReturn
	case *ast.GoStmt:
		return false
	}
	return true
}

// argStays reports whether argument i of a call, a pointer that must
// stay, does: the call is made at once, to a function of known body
// whose parameter there is a pointer it does not keep.
func (fl *flow) argStays(call *ast.CallExpr, i int) bool {
	if !fl.callsNow(call) {
		return false
	}
	fun := fl.child(call.Fun)
	for {
		switch f := ast.Unparen(fun).(type) {
		case *ast.IndexExpr:
			fun = f.X
			continue
		case *ast.IndexListExpr:
			fun = f.X
			continue
		}
		break
	}
	var obj types.Object
	offset := 0
	switch f := ast.Unparen(fun).(type) {
	case *ast.Ident:
		obj = fl.info.Uses[f]
	case *ast.SelectorExpr:
		if sel := fl.info.Selections[f]; sel != nil {
			switch sel.Kind() {
			case types.MethodVal:
				obj, offset = sel.Obj(), 1
			default:
				// A method expression, T.M(recv, args), as any other
				// function value: kept.
				return false
			}
		} else {
			obj = fl.info.Uses[f.Sel]
		}
	}
	switch o := obj.(type) {
	case *types.Builtin:
		switch o.Name() {
		case "len", "cap", "print", "println":
			return true
		}
		return false
	case *types.Func:
		sig := o.Type().(*types.Signature)
		if r := sig.Recv(); r != nil && offset == 1 {
			if _, isIface := r.Type().Underlying().(*types.Interface); isIface {
				return false
			}
		}
		if sig.Variadic() && i >= sig.Params().Len()-1 && !call.Ellipsis.IsValid() {
			return false
		}
		if i >= sig.Params().Len() {
			return false
		}
		if _, ok := sig.Params().At(i).Type().Underlying().(*types.Pointer); !ok {
			// To an interface or another type: converted, and kept.
			return false
		}
		k := fl.keeps(o)
		j := offset + i
		return k != nil && j < len(k) && !k[j]
	}
	return false
}
