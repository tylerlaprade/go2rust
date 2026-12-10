package rules

import (
	"fmt"
	"go/ast"
	"go/types"
	"strings"

	"go2rust/facts"
)

// ---- Calls (translation_rules.md 4.5).

func (e *Emitter) call(x *ast.CallExpr) string {
	fun := unparen(x.Fun)
	if tv := e.facts.Types.Types[fun]; tv.IsType() {
		return e.conversion(x)
	}
	if id, ok := fun.(*ast.Ident); ok {
		if b, ok := e.facts.Types.ObjectOf(id).(*types.Builtin); ok {
			return e.builtin(x, b.Name())
		}
	}
	if sel, ok := fun.(*ast.SelectorExpr); ok {
		if b, ok := e.facts.Types.ObjectOf(sel.Sel).(*types.Builtin); ok {
			// unsafe.Sizeof and friends.
			return e.builtin(x, "unsafe."+b.Name())
		}
		if s := e.facts.Types.Selections[sel]; s != nil && s.Kind() == types.MethodVal {
			return e.methodCall(x, sel, s)
		}
	}
	sig, _ := e.typeOf(fun).Underlying().(*types.Signature)
	if sig == nil {
		return unsupported("call", x)
	}
	pre, args := e.args(x, sig)
	if e.isNamedFunc(fun) {
		return block(pre, e.funcName(fun)+"("+strings.Join(args, ", ")+")")
	}
	fPre, fVal := e.operand(fun)
	return block(append(fPre, pre...), fVal+".get()("+strings.Join(args, ", ")+")")
}

// isNamedFunc reports a call of a declared function, not a function
// value.
func (e *Emitter) isNamedFunc(fun ast.Expr) bool {
	switch f := fun.(type) {
	case *ast.Ident:
		_, ok := e.facts.Types.ObjectOf(f).(*types.Func)
		return ok
	case *ast.SelectorExpr:
		if e.facts.Types.Selections[f] != nil {
			return false
		}
		_, ok := e.facts.Types.ObjectOf(f.Sel).(*types.Func)
		return ok
	case *ast.IndexExpr:
		return e.isNamedFunc(f.X)
	case *ast.IndexListExpr:
		return e.isNamedFunc(f.X)
	}
	return false
}

// args evaluates a call's arguments in order, converted to the
// parameters' types: f(g()) spreads g's results, and a variadic call
// packs its extra arguments into a slice.
func (e *Emitter) args(x *ast.CallExpr, sig *types.Signature) ([]string, []string) {
	params := sig.Params()
	paramType := func(i int) types.Type {
		if sig.Variadic() && i >= params.Len()-1 {
			st := params.At(params.Len() - 1).Type()
			if x.Ellipsis.IsValid() {
				return st
			}
			return st.Underlying().(*types.Slice).Elem()
		}
		return params.At(i).Type()
	}
	var pre, vals []string
	// One call's several results as the arguments.
	if len(x.Args) == 1 {
		if tup, ok := e.typeOf(x.Args[0]).(*types.Tuple); ok && tup.Len() > 1 {
			var names []string
			for i := 0; i < tup.Len(); i++ {
				names = append(names, e.fresh("r"))
			}
			pre = append(pre, fmt.Sprintf("let (%s) = %s;", strings.Join(names, ", "), e.expr(x.Args[0])))
			for i, n := range names {
				vals = append(vals, e.convertValue(n, tup.At(i).Type(), paramType(i)))
			}
			return pre, e.packVariadic(sig, vals, x)
		}
	}
	for i, a := range x.Args {
		v := e.convert(a, paramType(i))
		if !isSimple(v) && len(x.Args) > 1 {
			// Each argument in a temporary of its own keeps Go's order
			// even when a later argument's Rust borrows an earlier one.
			t := e.fresh("a")
			pre = append(pre, fmt.Sprintf("let %s = %s;", t, v))
			v = t
		}
		vals = append(vals, v)
	}
	return pre, e.packVariadic(sig, vals, x)
}

// packVariadic gathers the arguments past a variadic function's last
// parameter into a slice.
func (e *Emitter) packVariadic(sig *types.Signature, vals []string, x *ast.CallExpr) []string {
	if !sig.Variadic() || x.Ellipsis.IsValid() {
		return vals
	}
	n := sig.Params().Len() - 1
	if len(vals) < n {
		return vals
	}
	st := sig.Params().At(n).Type()
	extra := vals[n:]
	packed := "Slice::nil()"
	if len(extra) > 0 {
		packed = "Slice::from(vec![" + strings.Join(extra, ", ") + "])"
	}
	return append(vals[:n:n], e.wrap(packed, st))
}

// methodCall calls a method: through an interface by the interface's
// trait, otherwise as its receiver type's associated function, with the
// receiver passed as Go passes it: a copy, or a pointer.
func (e *Emitter) methodCall(x *ast.CallExpr, fun *ast.SelectorExpr, sel *types.Selection) string {
	m := sel.Obj().(*types.Func)
	sig := m.Type().(*types.Signature)
	recvT := e.typeOf(fun.X)
	if isInterface(recvT) && len(sel.Index()) == 1 {
		rPre, rVal := e.operand(fun.X)
		pre, args := e.args(x, sig)
		return block(append(rPre, pre...), e.ifaceCall(recvT, m, rVal, args))
	}
	recv, rpre := e.receiver(fun.X, sel)
	pre, args := e.args(x, sig)
	owner := e.methodOwner(m)
	return block(append(rpre, pre...), owner+"::"+ident(m.Name())+"("+strings.Join(append([]string{recv}, args...), ", ")+")")
}

// ifaceCall calls a method of an interface value.
func (e *Emitter) ifaceCall(t types.Type, m *types.Func, recv string, args []string) string {
	if n, ok := types.Unalias(t).(*types.Named); ok {
		trait := e.objName(n.Obj())
		if n.Obj().Pkg() == nil {
			trait = n.Obj().Name()
		}
		return trait + "::" + ident(m.Name()) + "(&" + recv + prefixComma(args) + ")"
	}
	sig := m.Type().(*types.Signature)
	var ts []string
	for i := 0; i < sig.Params().Len(); i++ {
		ts = append(ts, e.rustType(sig.Params().At(i).Type()))
	}
	return fmt.Sprintf("{ let r = %s; let f: fn(&Val%s) -> %s = unsafe { std::mem::transmute(r.method(%q)) }; f(r.val()%s) }",
		recv, prefixComma(ts), e.tupleType(sig.Results()), m.Id(), prefixComma(args))
}

// methodOwner is the type whose impl declares a method.
func (e *Emitter) methodOwner(m *types.Func) string {
	recv := m.Type().(*types.Signature).Recv().Type()
	if p, ok := recv.(*types.Pointer); ok {
		recv = p.Elem()
	}
	if n, ok := types.Unalias(recv).(*types.Named); ok {
		return e.objName(n.Obj())
	}
	return e.rustType(recv)
}

// receiver is the receiver argument of a concrete method call: the
// pointer for a pointer method, a copy for a value method, reached
// through the embedded fields of a promoted method.
func (e *Emitter) receiver(x ast.Expr, sel *types.Selection) (string, []string) {
	m := sel.Obj().(*types.Func)
	recvType := m.Type().(*types.Signature).Recv().Type()
	_, ptrRecv := recvType.(*types.Pointer)
	path := sel.Index()[:len(sel.Index())-1]
	xt := e.typeOf(x)
	if !isPointer(xt) && !e.isAddressable(x) {
		// A value that is not a variable, such as a call's result: only
		// value methods apply, and the receiver is read from the value.
		pre, v := e.operand(x)
		t := xt
		for _, i := range path {
			st := t.Underlying().(*types.Struct)
			v = v + "." + fieldIdent(st, i)
			t = st.Field(i).Type()
		}
		if len(path) > 0 {
			v += ".clone()"
		}
		return v, pre
	}
	var pre []string
	var root, ppath string
	switch {
	case len(path) == 0 && isPointer(xt):
		pre, root = e.operand(x)
	case len(path) == 0:
		pre, root, ppath = e.placeOf(x)
	default:
		var embT types.Type = xt
		for _, i := range path {
			if pt, ok := embT.Underlying().(*types.Pointer); ok {
				embT = pt.Elem()
			}
			embT = embT.Underlying().(*types.Struct).Field(i).Type()
		}
		pre, root, ppath = e.fieldPlace(x, path)
		if isPointer(embT) {
			// The embedded field is itself a pointer: it points to the
			// receiver.
			tmp := e.fresh("p")
			pre = append(pre, fmt.Sprintf("let %s = %s;", tmp, e.readPlace(root, ppath, embT)))
			root, ppath = tmp, ""
		}
	}
	if ptrRecv {
		return e.addrPlace(root, ppath), pre
	}
	return e.readPlace(root, ppath, recvType), pre
}

// methodValue is x.M not called: a function that calls M on the receiver
// as it is now (4.4).
func (e *Emitter) methodValue(x *ast.SelectorExpr, sel *types.Selection) string {
	m := sel.Obj().(*types.Func)
	sig := m.Type().(*types.Signature)
	var ps, as []string
	for i := 0; i < sig.Params().Len(); i++ {
		a := fmt.Sprintf("a%d", i)
		ps = append(ps, a+": "+e.rustType(sig.Params().At(i).Type()))
		as = append(as, a)
	}
	res := e.tupleType(sig.Results())
	if isInterface(e.typeOf(x.X)) && len(sel.Index()) == 1 {
		rPre, rVal := e.operand(x.X)
		body := e.ifaceCall(e.typeOf(x.X), m, "r", as)
		return block(append(rPre, "let r = "+rVal+";"), fmt.Sprintf("Func::from(move |%s| -> %s { %s })", strings.Join(ps, ", "), res, body))
	}
	recv, pre := e.receiver(x.X, sel)
	call := fmt.Sprintf("%s::%s(%s)", e.methodOwner(m), ident(m.Name()), strings.Join(append([]string{"r.clone()"}, as...), ", "))
	return block(append(pre, "let r = "+recv+";"), fmt.Sprintf("Func::from(move |%s| -> %s { %s })", strings.Join(ps, ", "), res, call))
}

// methodExpr is T.M: a function taking the receiver first.
func (e *Emitter) methodExpr(x *ast.SelectorExpr, sel *types.Selection) string {
	m := sel.Obj().(*types.Func)
	sig := e.typeOf(x).(*types.Signature)
	var ps, as []string
	for i := 0; i < sig.Params().Len(); i++ {
		a := fmt.Sprintf("a%d", i)
		ps = append(ps, a+": "+e.rustType(sig.Params().At(i).Type()))
		as = append(as, a)
	}
	res := e.tupleType(sig.Results())
	if isInterface(sel.Recv()) {
		return fmt.Sprintf("Func::from(move |%s| -> %s { %s })", strings.Join(ps, ", "), res, e.ifaceCall(sel.Recv(), m, "a0", as[1:]))
	}
	return fmt.Sprintf("Func::from(move |%s| -> %s { %s::%s(%s) })", strings.Join(ps, ", "), res, e.methodOwner(m), ident(m.Name()), strings.Join(as, ", "))
}

// ---- Conversions (4.8).

func (e *Emitter) conversion(x *ast.CallExpr) string {
	to := e.typeOf(x.Fun)
	arg := x.Args[0]
	from := e.typeOf(arg)
	if isNilExpr(e, arg) {
		return e.zeroValue(to)
	}
	if isInterface(to) {
		return e.convert(arg, to)
	}
	v := e.under(e.expr(arg), from)
	fu, tu := from.Underlying(), to.Underlying()
	var r string
	switch {
	case isString(tu) && isIntegerType(fu):
		r = "GoString::from_rune(" + v + " as i64)"
	case isString(tu) && isByteSlice(fu):
		r = "GoString::from_bytes(" + v + ".as_slice())"
	case isString(tu) && isRuneSlice(fu):
		r = "GoString::from_runes(&" + v + ")"
	case isByteSlice(tu) && isString(fu):
		r = "Slice::from(" + v + ".as_bytes().to_vec())"
	case isRuneSlice(tu) && isString(fu):
		r = v + ".to_runes()"
	case isNumeric(tu) && isNumeric(fu):
		r = numericConversion(v, fu.(*types.Basic), tu.(*types.Basic))
	case isUnsafePointer(tu) || isUnsafePointer(fu):
		r = e.unsafeConversion(v, from, to)
	default:
		// Identical underlying types: the value as it is, renamed.
		r = v
	}
	return e.wrap(r, to)
}

func isIntegerType(t types.Type) bool {
	b, ok := t.(*types.Basic)
	return ok && b.Info()&types.IsInteger != 0
}

func isNumeric(t types.Type) bool {
	b, ok := t.(*types.Basic)
	return ok && b.Info()&types.IsNumeric != 0
}

func isUnsafePointer(t types.Type) bool {
	b, ok := t.Underlying().(*types.Basic)
	return ok && b.Kind() == types.UnsafePointer
}

func isByteSlice(t types.Type) bool {
	s, ok := t.(*types.Slice)
	if !ok {
		return false
	}
	b, ok := s.Elem().Underlying().(*types.Basic)
	return ok && b.Kind() == types.Byte
}

func isRuneSlice(t types.Type) bool {
	s, ok := t.(*types.Slice)
	if !ok {
		return false
	}
	b, ok := s.Elem().Underlying().(*types.Basic)
	return ok && b.Kind() == types.Rune
}

// numericConversion converts between numeric types as Go does.
func numericConversion(v string, from, to *types.Basic) string {
	ft, tt := basicType(from), basicType(to)
	switch {
	case to.Info()&types.IsComplex != 0:
		if from.Info()&types.IsComplex != 0 {
			return tt + "::from_other(" + v + ")"
		}
		return unsupported("conversion of a real number to complex", v)
	case from.Info()&types.IsFloat != 0 && to.Info()&types.IsInteger != 0:
		return fmt.Sprintf("go_float_to_int::<%s, %s>(%s)", ft, tt, v)
	}
	return "(" + v + " as " + tt + ")"
}

// unsafeConversion converts to and from unsafe.Pointer.
func (e *Emitter) unsafeConversion(v string, from, to types.Type) string {
	switch {
	case isUnsafePointer(to) && isPointer(from):
		return "UPtr::from_ptr(&" + v + ")"
	case isPointer(to) && isUnsafePointer(from):
		return v + ".to_ptr::<" + e.rustType(to.Underlying().(*types.Pointer).Elem()) + ">()"
	case isUnsafePointer(to) && isIntegerType(from.Underlying()):
		return "UPtr::from_addr(" + v + " as u64)"
	case isIntegerType(to.Underlying()) && isUnsafePointer(from):
		return "(" + v + ".addr() as " + e.rustType(to.Underlying()) + ")"
	}
	return v
}

// ---- Function literals (4.9).

func (e *Emitter) funcLit(x *ast.FuncLit) string {
	fn := e.facts.Funcs[x]
	saved := e.fn
	e.fn = fn
	defer func() { e.fn = saved }()
	var ps []string
	var prologue strings.Builder
	for i := 0; i < fn.Sig.Params().Len(); i++ {
		ps = append(ps, e.param(fn.Sig.Params().At(i), &prologue))
	}
	res := e.tupleType(fn.Sig.Results())
	// Each captured variable is its Ptr, cloned into the closure.
	var caps []string
	for _, v := range fn.Captures {
		if e.isGlobal(v) || e.facts.ShapeOf(v) != facts.Shared {
			continue
		}
		caps = append(caps, fmt.Sprintf("let %s = %s.clone();", ident(v.Name()), ident(v.Name())))
	}
	body := prologue.String() + e.funcBody(fn, x.Body)
	closure := fmt.Sprintf("Func::from(move |%s| -> %s {\n%s})", strings.Join(ps, ", "), res, body)
	if len(caps) == 0 {
		return closure
	}
	return "{ " + strings.Join(caps, " ") + "\n" + closure + " }"
}
