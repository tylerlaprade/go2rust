package rules

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strconv"
	"strings"

	"go2rust/facts"
)

// ---- Calls (translation_rules.md 4.5).

func (e *Emitter) call(x *ast.CallExpr) string {
	return block(e.callParts(x))
}

// callParts is a call with the statements that go before it kept apart.
func (e *Emitter) callParts(x *ast.CallExpr) ([]string, string) {
	fun := unparen(x.Fun)
	if tv := e.facts.Types.Types[fun]; tv.IsType() {
		return nil, e.conversion(x)
	}
	if id, ok := fun.(*ast.Ident); ok {
		if b, ok := e.facts.Types.ObjectOf(id).(*types.Builtin); ok {
			return nil, e.builtin(x, b.Name())
		}
	}
	if sel, ok := fun.(*ast.SelectorExpr); ok {
		if b, ok := e.facts.Types.ObjectOf(sel.Sel).(*types.Builtin); ok {
			// unsafe.Sizeof and friends.
			return nil, e.builtin(x, "unsafe."+b.Name())
		}
	}
	if sel, ok := selectorOf(fun); ok {
		if s := e.facts.Types.Selections[sel]; s != nil && s.Kind() == types.MethodVal {
			return e.methodCall(x, sel, s)
		}
	}
	sig, _ := core(e.typeOf(fun)).(*types.Signature)
	if sig == nil {
		return nil, unsupported("call", x)
	}
	pre, args := e.args(x, sig)
	if e.isNamedFunc(fun) {
		return pre, e.funcName(fun) + "(" + strings.Join(args, ", ") + ")"
	}
	// A function value of a named func type is its newtype's value.
	return pre, startingAlso(x.Lparen, e.under(e.expr(fun), e.typeOf(fun))) + ".get()(" + strings.Join(args, ", ") + ")"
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

// isInstance reports a generic function, whose Rust may take its type
// arguments from the call's arguments.
func (e *Emitter) isInstance(fun ast.Expr) bool {
	switch f := unparen(fun).(type) {
	case *ast.Ident:
		_, ok := e.facts.Types.Instances[f]
		return ok
	case *ast.SelectorExpr:
		return e.isInstance(f.Sel)
	case *ast.IndexExpr:
		return e.isInstance(f.X)
	case *ast.IndexListExpr:
		return e.isInstance(f.X)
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
			return core(st).(*types.Slice).Elem()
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
			return pre, e.packVariadic(sig, vals, x, asWritten)
		}
	}
	for i, a := range x.Args {
		value := e.given
		if e.isInstance(x.Fun) {
			value = e.convert
		}
		vals = append(vals, bare(value(a, paramType(i))))
	}
	return pre, e.packVariadic(sig, vals, x, argumentsMarked(x))
}

// packVariadic gathers the arguments past a variadic function's last
// parameter into a slice, as the Variadic the parameter is (paramType).
func (e *Emitter) packVariadic(sig *types.Signature, vals []string, x *ast.CallExpr, written func(int, string) string) []string {
	n := len(vals)
	if sig.Variadic() {
		n = min(n, sig.Params().Len()-1)
	}
	extra := vals[n:]
	vals = slices.Clone(vals[:n])
	for i, v := range vals {
		vals[i] = written(i, v)
	}
	if !sig.Variadic() || n < sig.Params().Len()-1 {
		return vals
	}
	if x.Ellipsis.IsValid() {
		// f(xs...): the slice itself.
		return append(vals, written(n, "Variadic("+extra[0]+")"))
	}
	if len(extra) == 0 {
		return append(vals, "Variadic(gort::Slice::nil())")
	}
	macro, boxed := "args!", make([]string, len(extra))
	for i, v := range extra {
		inner, ok := strings.CutPrefix(v, "Iface::new")
		if !ok || !strings.HasSuffix(inner, ")") || bare(inner) == inner {
			macro, boxed = "variadic!", slices.Clone(extra)
			break
		}
		boxed[i] = bare(bare(inner))
	}
	for i, v := range boxed {
		boxed[i] = written(n+i, v)
	}
	return append(vals, macro+"["+strings.Join(boxed, ", ")+"]")
}

// methodCall calls a method: through an interface by the interface's
// trait, otherwise as its receiver type's associated function, with the
// receiver passed as Go passes it: a copy, or a pointer.
func (e *Emitter) methodCall(x *ast.CallExpr, fun *ast.SelectorExpr, sel *types.Selection) ([]string, string) {
	m := sel.Obj().(*types.Func)
	sig := m.Type().(*types.Signature)
	if owner := sig.Recv().Type(); isInterface(owner) {
		// A method of an interface: of x itself, or of the interface
		// field it is promoted from, called through that value's own
		// interface type, whose itab it holds.
		var recv string
		var rpre []string
		var static types.Type
		if isTypeParam(e.typeOf(fun.X)) {
			// A method of a type parameter's constraint: through the
			// value in an interface, whose descriptor has its methods.
			// The value is the receiver, a pointer as it is.
			recv = "Iface::new(" + bare(e.expr(fun.X)) + ")"
			static = types.NewInterfaceType(nil, nil)
		} else {
			recv, rpre = e.receiver(fun.X, sel)
			static = ifaceRecvType(e.typeOf(fun.X), sel)
		}
		pre, args := e.args(x, sig)
		return append(rpre, pre...), e.ifaceCall(static, m, recv, args)
	}
	recv, rpre := e.receiver(fun.X, sel)
	pre, args := e.args(x, e.instantiatedSig(fun.Sel, sig))
	return append(rpre, pre...), e.methodName(m, fun.Sel) + "(" + strings.Join(append([]string{bare(recv)}, args...), ", ") + ")"
}

// ifaceCall calls method m through recv, a value of the interface type
// t: through t's associated function for a named t or an unnamed
// interface's newtype, which indexes the value's itab by the method's
// place in t's method set; and through its key in the dynamic type's
// methods for Iface, an interface whose values hold their dynamic type
// (a type parameter's value, boxed).
func (e *Emitter) ifaceCall(t types.Type, m *types.Func, recv string, args []string) string {
	owner := ""
	switch u := types.Unalias(t).(type) {
	case *types.Named:
		owner = e.rustType(u)
		if u.TypeArgs().Len() > 0 {
			owner = "<" + owner + ">"
		}
	case *types.Interface:
		if ifaceShaped(u) {
			owner = e.rustType(u)
			if strings.Contains(owner, "<") {
				owner = "<" + owner + ">"
			}
		}
	}
	if owner != "" {
		return owner + "::" + methodIdent(m, sortedMethods(core(t).(*types.Interface))) + "(&" + recv + prefixComma(args) + ")"
	}
	sig := m.Type().(*types.Signature)
	var ts []string
	for i := 0; i < sig.Params().Len(); i++ {
		ts = append(ts, e.paramType(sig, i))
	}
	which := strconv.Quote(dynamicKey(m))
	// The arguments are read after r and f are bound: they must not be
	// names the arguments use.
	r, f := e.tmpName("r"), e.tmpName("f")
	return fmt.Sprintf("{ let %s = %s; let %s = %s.method::<fn(gort::Receiver%s) -> %s>(%s); %s(%s.receiver()%s) }",
		r, recv, f, r, prefixComma(ts), e.tupleType(sig.Results()), which, f, r, prefixComma(args))
}

// ifaceRecvType is the interface type of the value an interface method
// is called on: x's own, or that of the embedded field it is promoted
// from.
func ifaceRecvType(x types.Type, sel *types.Selection) types.Type {
	t := x
	idx := sel.Index()
	for _, i := range idx[:len(idx)-1] {
		if p, ok := core(t).(*types.Pointer); ok {
			t = p.Elem()
		}
		t = core(t).(*types.Struct).Field(i).Type()
	}
	return t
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

func (e *Emitter) methodName(m *types.Func, id *ast.Ident) string {
	return e.methodOwner(m) + "::" + memberIdent(m.Name()) + e.typeArgs(id)
}

func (e *Emitter) typeArgs(id *ast.Ident) string {
	args := e.facts.Types.Instances[id].TypeArgs
	if args.Len() == 0 {
		return ""
	}
	var names []string
	for i := 0; i < args.Len(); i++ {
		names = append(names, e.rustType(args.At(i)))
	}
	return "::<" + strings.Join(names, ", ") + ">"
}

func (e *Emitter) instantiatedSig(id *ast.Ident, sig *types.Signature) *types.Signature {
	if inst, ok := e.facts.Types.Instances[id]; ok {
		return inst.Type.(*types.Signature)
	}
	return sig
}

func selectorOf(fun ast.Expr) (*ast.SelectorExpr, bool) {
	switch f := unparen(fun).(type) {
	case *ast.SelectorExpr:
		return f, true
	case *ast.IndexExpr:
		return selectorOf(f.X)
	case *ast.IndexListExpr:
		return selectorOf(f.X)
	}
	return nil, false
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
		v := e.expr(x)
		t := xt
		for _, i := range path {
			if pt, ok := core(t).(*types.Pointer); ok {
				// An embedded pointer on the way: what it points to.
				v, t = placed(x.End(), v+".load()"), pt.Elem()
			}
			st := core(t).(*types.Struct)
			v = v + fieldStep(t, st, i)
			t = st.Field(i).Type()
		}
		if _, ok := core(t).(*types.Pointer); ok && !ptrRecv {
			// A value method promoted through an embedded pointer: the
			// value it points to, which panics when it is nil.
			v = placed(x.End(), v+".load()")
		}
		return v, nil
	}
	var pre []string
	var root, ppath string
	var at []token.Pos
	switch {
	case len(path) == 0 && isPointer(xt):
		root = e.recvOperand(x)
		at = []token.Pos{x.End()}
	case len(path) == 0 && ptrRecv:
		pre, addr := e.addrOf(x)
		return addr, pre
	case len(path) == 0:
		pre, root, ppath = e.placeOf(x)
		at = e.accessPositions(x)
	default:
		var embT types.Type = xt
		for _, i := range path {
			if pt, ok := core(embT).(*types.Pointer); ok {
				embT = pt.Elem()
			}
			embT = core(embT).(*types.Struct).Field(i).Type()
		}
		pre, root, ppath = e.fieldPlace(x, path)
		at = e.fieldPositions(x, path)
		if isPointer(embT) {
			// The embedded field is itself a pointer: it points to the
			// receiver.
			root, ppath = placedAcross(at, e.readPlace(root, ppath, embT)), ""
			at = []token.Pos{x.End()}
		}
	}
	if ptrRecv {
		return placedAcross(at, e.addrPlace(root, ppath)), pre
	}
	return placedAcross(at, e.readPlace(root, ppath, recvType)), pre
}

// methodValue is x.M not called: a function that calls M on the receiver
// as it is now (4.4).
func (e *Emitter) methodValue(x *ast.SelectorExpr, sel *types.Selection) string {
	sig := e.instantiatedSig(x.Sel, sel.Obj().Type().(*types.Signature))
	var ps, as []string
	for i := 0; i < sig.Params().Len(); i++ {
		a := fmt.Sprintf("a%d_", i)
		ps = append(ps, a+": "+e.paramType(sig, i))
		as = append(as, a)
	}
	res := e.tupleType(sig.Results())
	pre, r, call := e.boundMethod(x, sel)
	return block(pre, e.methodFunc(x, sel, r, fmt.Sprintf("move |%s| -> %s", strings.Join(ps, ", "), res), call(as)))
}

// methodFunc is the func value of a method value, whose receiver is
// `receiver`, or of a method expression, which has none yet: a closure
// that calls the method, with the name gc gives the function it writes.
func (e *Emitter) methodFunc(x *ast.SelectorExpr, sel *types.Selection, receiver, closure, call string) string {
	m := sel.Obj().(*types.Func)
	ofInterface := isInterface(m.Signature().Recv().Type())
	if LiteralForMethod(sel) {
		frame := "gort::Frame::named(" + rustStrLit(frameName(m)) + ")"
		switch {
		case ofInterface && receiver != "":
			frame = fmt.Sprintf("gort::Frame::method(%s.ty(), %s)", receiver, rustStrLit(keyID(m)))
		case ofInterface:
			frame = "gort::Frame::FIRST"
		}
		return fmt.Sprintf("gort::literal_for!(%s, %s %s)", frame, closure, placedLiteral("{\n"+entryMarkAt(x.Pos())+call+"\n}"))
	}
	closure += " { " + call + " }"
	name := rustStrLit(frameName(m))
	if ofInterface {
		name = rustStrLit(keyID(m))
	}
	switch {
	case ofInterface && receiver != "":
		return fmt.Sprintf("gort::interface_method_value!(%s, %s, %s)", receiver, closure, name)
	case ofInterface:
		return fmt.Sprintf("gort::interface_method_expression!(%s, %s)", closure, name)
	case receiver != "":
		return fmt.Sprintf("gort::method_value!(%s, %s, %s)", receiver, closure, name)
	}
	return fmt.Sprintf("gort::method_expression!(%s, %s)", closure, name)
}

// LiteralForMethod reports a method value or method expression that gc
// writes a function literal for, in place of a function of the method's
// own: of a method with type arguments, or of a type that depends on the
// type parameters of the function it is in.
func LiteralForMethod(sel *types.Selection) bool {
	m := sel.Obj().(*types.Func)
	if m.Origin().Signature().TypeParams().Len() > 0 {
		return true
	}
	if sel.Kind() == types.MethodExpr {
		return !isInterface(sel.Recv()) && !isTypeParam(sel.Recv()) && facts.HasTypeParam(sel.Recv())
	}
	receiver := m.Signature().Recv().Type()
	return isTypeParam(sel.Recv()) || !isInterface(receiver) && facts.HasTypeParam(receiver)
}

// LiteralForFunc reports a generic function used as a value whose type
// arguments depend on the type parameters of the function it is in: gc
// writes a function literal for it too.
func LiteralForFunc(info *types.Info, x ast.Expr) bool {
	id := functionNamed(info, x)
	if id == nil {
		return false
	}
	args := info.Instances[id].TypeArgs
	for i := range args.Len() {
		if facts.HasTypeParam(args.At(i)) {
			return true
		}
	}
	return false
}

func functionNamed(info *types.Info, x ast.Expr) *ast.Ident {
	switch x := unparen(x).(type) {
	case *ast.Ident:
		if _, ok := info.Uses[x].(*types.Func); ok {
			return x
		}
	case *ast.SelectorExpr:
		if info.Selections[x] == nil {
			return functionNamed(info, x.Sel)
		}
	case *ast.IndexExpr:
		return functionNamed(info, x.X)
	case *ast.IndexListExpr:
		return functionNamed(info, x.X)
	}
	return nil
}

func (e *Emitter) passedOn(sig *types.Signature, first int) (params, args []string) {
	for i := range sig.Params().Len() {
		a := fmt.Sprintf("a%d_", first+i)
		params = append(params, a+": "+e.paramType(sig, i))
		args = append(args, a)
	}
	return params, args
}

func (e *Emitter) boundMethod(x *ast.SelectorExpr, sel *types.Selection) (pre []string, r string, call func(args []string) string) {
	m := sel.Obj().(*types.Func)
	r = e.fresh("r")
	if owner := m.Type().(*types.Signature).Recv().Type(); isInterface(owner) {
		var recv string
		var static types.Type
		if isTypeParam(e.typeOf(x.X)) {
			var v string
			pre, v = e.operand(x.X)
			recv = "Iface::new(" + v + ")"
			static = types.NewInterfaceType(nil, nil)
		} else {
			recv, pre = e.receiver(x.X, sel)
			static = ifaceRecvType(e.typeOf(x.X), sel)
		}
		return append(pre, "let "+r+" = "+recv+";", "if "+r+".is_nil() { gort::panic::nil_deref() }"), r, func(args []string) string {
			return e.ifaceCall(static, m, r, args)
		}
	}
	recv, pre := e.receiver(x.X, sel)
	return append(pre, "let "+r+" = "+bare(recv)+";"), r, func(args []string) string {
		return fmt.Sprintf("%s(%s)", e.methodName(m, x.Sel), strings.Join(append([]string{r}, args...), ", "))
	}
}

// methodExpr is T.M: a function taking the receiver first.
func (e *Emitter) methodExpr(x *ast.SelectorExpr, sel *types.Selection) string {
	m := sel.Obj().(*types.Func)
	sig := e.instantiatedSig(x.Sel, m.Type().(*types.Signature))
	ps, as := e.passedOn(sig, 1)
	ps, as = append([]string{"a0_: " + e.rustType(sel.Recv())}, ps...), append([]string{"a0_"}, as...)
	res := e.tupleType(sig.Results())
	var call string
	if isInterface(sel.Recv()) {
		call = e.ifaceCall(sel.Recv(), m, "a0_", as[1:])
	} else {
		call = e.selectedCall(sel, x.Sel, "a0_", as[1:])
	}
	return e.methodFunc(x, sel, "", fmt.Sprintf("move |%s| -> %s", strings.Join(ps, ", "), res), call)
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
	fu, tu := core(from), core(to)
	if tp, ok := types.Unalias(to).(*types.TypeParam); ok && coreType(tp) != nil {
		// To a type parameter with a core type: convert to the core
		// type, then wrap.
		tu = coreType(tp).Underlying()
	}
	if r, ok := e.sameMemory(v, from, to); ok {
		return e.wrap(r, to)
	}
	// A channel to a channel type of one direction: the same channel.
	if fc, ok := fu.(*types.Chan); ok {
		if tc, ok := tu.(*types.Chan); ok && fc.Dir() != tc.Dir() {
			return e.wrap(v+chanDirection(tc), to)
		}
	}
	// A slice to an array, or to a pointer to one: its first N elements,
	// copied or shared.
	if _, ok := fu.(*types.Slice); ok {
		if a, ok := tu.(*types.Array); ok {
			return e.wrap(placed(exprPos(arg), fmt.Sprintf("%s.to_array::<%d>()", v, a.Len())), to)
		}
		if p, ok := tu.(*types.Pointer); ok {
			if a, ok := core(p.Elem()).(*types.Array); ok {
				return e.wrap(e.arrayPtrOf(placed(exprPos(arg), fmt.Sprintf("%s.to_array_ptr::<%d>()", v, a.Len())), p.Elem()), to)
			}
		}
	}
	var r string
	switch {
	case isString(tu) && isIntegerType(fu):
		r = "GoString::from_rune(" + v + " as i64)"
	case isString(tu) && isByteSlice(fu):
		r = "GoString::from_bytes(" + e.elemsUnder(v+".as_slice()", fu, "u8") + ")"
	case isString(tu) && isRuneSlice(fu):
		r = "GoString::from_runes(&" + v + ")"
		if elemNamed(fu) {
			r = fmt.Sprintf("GoString::from_runes(&gort::Slice::from(%s.as_slice().iter().map(|v_| %s).collect::<std::vec::Vec<i32>>()))", v, e.under("(*v_)", fu.(*types.Slice).Elem()))
		}
	case isByteSlice(tu) && isString(fu):
		r = "gort::Slice::from(" + e.elemsOf(v+".as_bytes()", tu) + ")"
	case isRuneSlice(tu) && isString(fu):
		r = v + ".to_runes()"
		if elemNamed(tu) {
			r = "gort::Slice::from(" + e.elemsOf(r+".as_slice()", tu) + ")"
		}
	case isTypeParam(fu) && isString(tu):
		r = textTrait(fu) + "::to_go_string(&" + v + ")"
	case isTypeParam(fu) && isByteSlice(tu):
		r = "GoBytes::to_bytes(&" + v + ")"
	case isTypeParam(tu) && isString(fu):
		return fmt.Sprintf("<%s as %s>::from_go_string(%s)", e.rustType(to), textTrait(tu), v)
	case isTypeParam(tu) && isByteSlice(fu):
		return fmt.Sprintf("<%s as GoBytes>::from_bytes(%s)", e.rustType(to), v)
	case isTypeParam(fu) && isRuneSlice(tu):
		r = "GoRunes::to_runes(&" + v + ")"
	case isTypeParam(tu) && isRuneSlice(fu):
		return fmt.Sprintf("<%s as GoRunes>::from_runes(%s)", e.rustType(to), v)
	case types.Identical(from, to) && isTypeParam(tu):
		return v
	case isText(tu) && isText(fu):
		return fmt.Sprintf("%s::convert::<%s>(&%s)", textTrait(fu), e.rustType(to), v)
	case isTypeParam(tu) || isTypeParam(fu):
		// A number to or from a union type parameter.
		r = fmt.Sprintf("go_convert::<%s, %s>(%s)", e.rustType(from), e.rustType(to), e.expr(arg))
		return r
	case isNumeric(tu) && isNumeric(fu) && isComplex(fu) && !isComplex(tu):
		// A constant to a type parameter: Go converts no other number
		// between complex and real.
		r = numericConversion(v+".re", types.Typ[types.Float64], tu.(*types.Basic))
	case isNumeric(tu) && isNumeric(fu) && !isComplex(fu) && isComplex(tu):
		part := types.Typ[types.Float64]
		if tu.(*types.Basic).Kind() == types.Complex64 {
			part = types.Typ[types.Float32]
		}
		r = fmt.Sprintf("%s::new(%s, 0.0)", basicType(tu.(*types.Basic)), numericConversion(v, fu.(*types.Basic), part))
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

func isText(t types.Type) bool {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	return ok && (isTextSeq(tp, isByteSlice) || isRuneSeq(tp))
}

func textTrait(t types.Type) string {
	if isRuneSeq(types.Unalias(t).(*types.TypeParam)) {
		return "GoRunes"
	}
	return "GoBytes"
}

func isIntegerType(t types.Type) bool {
	b, ok := t.(*types.Basic)
	return ok && b.Info()&types.IsInteger != 0
}

func isNumeric(t types.Type) bool {
	b, ok := t.(*types.Basic)
	return ok && b.Info()&types.IsNumeric != 0
}

func isComplex(t types.Type) bool {
	b, ok := t.(*types.Basic)
	return ok && b.Info()&types.IsComplex != 0
}

func isUnsafePointer(t types.Type) bool {
	b, ok := core(t).(*types.Basic)
	return ok && b.Kind() == types.UnsafePointer
}

// elemNamed reports a slice whose elements are of a named type, a
// newtype of their basic type in Rust.
func elemNamed(t types.Type) bool {
	_, named := types.Unalias(t.(*types.Slice).Elem()).(*types.Named)
	return named
}

// elemsUnder is a slice's elements as bytes: the elements themselves,
// or unwrapped from their named type.
func (e *Emitter) elemsUnder(elems string, t types.Type, basic string) string {
	if !elemNamed(t) {
		return elems
	}
	return fmt.Sprintf("&%s.iter().map(|v_| %s).collect::<std::vec::Vec<%s>>()", elems, e.under("(*v_)", t.(*types.Slice).Elem()), basic)
}

// elemsOf is basic values as a vector of a slice's elements: copied, or
// wrapped in their named type.
func (e *Emitter) elemsOf(elems string, t types.Type) string {
	if !elemNamed(t) {
		return elems + ".to_vec()"
	}
	return fmt.Sprintf("%s.iter().map(|v_| %s).collect::<std::vec::Vec<_>>()", elems, e.wrap("*v_", t.(*types.Slice).Elem()))
}

func isByteSlice(t types.Type) bool {
	s, ok := t.(*types.Slice)
	if !ok {
		return false
	}
	b, ok := core(s.Elem()).(*types.Basic)
	return ok && b.Kind() == types.Byte
}

func isRuneSlice(t types.Type) bool {
	s, ok := t.(*types.Slice)
	if !ok {
		return false
	}
	b, ok := core(s.Elem()).(*types.Basic)
	return ok && b.Kind() == types.Rune
}

// numericConversion converts between numeric types as Go does.
func numericConversion(v string, from, to *types.Basic) string {
	ft, tt := basicType(from), basicType(to)
	switch {
	case to.Info()&types.IsComplex != 0:
		if from.Info()&types.IsComplex != 0 {
			if ft == tt {
				return v
			}
			return tt + "::from_other(" + v + ")"
		}
		return unsupported("conversion of a real number to complex", v)
	case from.Info()&types.IsFloat != 0 && to.Info()&types.IsInteger != 0:
		return fmt.Sprintf("go_float_to_int::<%s, %s>(%s)", ft, tt, v)
	case ft == tt && from.Info()&types.IsUntyped == 0:
		// One Rust type, as int(n) of a named int's value or rune(c) of
		// an int32: the value as it is.
		return v
	}
	return "(" + v + " as " + tt + ")"
}

// unsafeConversion converts to and from unsafe.Pointer.
func (e *Emitter) unsafeConversion(v string, from, to types.Type) string {
	switch {
	case isUnsafePointer(to) && isPointer(from):
		return "UPtr::from_ptr(&" + v + ")"
	case isPointer(to) && isUnsafePointer(from):
		return v + ".to_ptr::<" + e.rustType(core(to).(*types.Pointer).Elem()) + ">()"
	case isUnsafePointer(to) && isIntegerType(core(from)):
		return "UPtr::from_addr(" + v + " as usize)"
	case isIntegerType(core(to)) && isUnsafePointer(from):
		return "(" + v + ".addr() as " + basicType(core(to).(*types.Basic)) + ")"
	}
	return v
}

// ---- Function literals (4.9).

func (e *Emitter) funcLit(x *ast.FuncLit) string {
	caps, ps, res, body := e.funcLitParts(x)
	// A literal that says recover checks first thing whether it is the
	// deferred call (3.12); one that does not is no deferred call's
	// recoverer, and its func value says so by its own code.
	constructor := ""
	if e.facts.Funcs[x].Names["recover"] {
		constructor = "recovering, "
	}
	closure := fmt.Sprintf("gort::func!(%smove |%s| -> %s %s)", constructor, strings.Join(ps, ", "), res, placedLiteral("{\n"+body+"}"))
	if len(caps) == 0 {
		return closure
	}
	return "{ " + strings.Join(caps, " ") + "\n" + closure + " }"
}

// funcLitParts are a function literal's pieces: the captured variables
// cloned for the closure, its parameters, its result type and its body.
func (e *Emitter) funcLitParts(x *ast.FuncLit) (caps, ps []string, res, body string) {
	fn := e.facts.Funcs[x]
	// Bound where the literal is, in the function around it.
	for _, v := range fn.Captures {
		if c := e.captured(v); c != "" {
			caps = append(caps, c)
		}
	}
	saved := e.fn
	e.fn = fn
	defer func() { e.fn = saved }()
	var prologue strings.Builder
	for i := 0; i < fn.Sig.Params().Len(); i++ {
		ps = append(ps, e.sigParam(fn.Sig, i, &prologue))
	}
	res = e.tupleType(fn.Sig.Results())
	return caps, ps, res, entryMark(x.Body) + prologue.String() + e.funcBody(fn, x.Body) + posMark(x.Pos())
}

// captured binds a variable a closure captures, where the closure is
// made, under the name the closure's body uses, when that is another
// name: a plain value receiver is self where the closure is made.
// Otherwise nothing: a closure that moves a variable in copies it, a
// shared variable's Ptr or a plain variable's value, and reaches a
// package variable where it is.
func (e *Emitter) captured(v *types.Var) string {
	from, name := e.varName(v), e.localName(v)
	if e.isGlobal(v) || from == name {
		return ""
	}
	return fmt.Sprintf("let %s = %s;", name, from)
}
