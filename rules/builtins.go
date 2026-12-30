package rules

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/types"
	"strings"

	"go2rust/facts"
)

// ---- Builtins (translation_rules.md 4.10).

func (e *Emitter) builtin(x *ast.CallExpr, name string) string {
	arg := func(i int) string { return e.expr(x.Args[i]) }
	argU := func(i int) string { return e.under(e.expr(x.Args[i]), e.typeOf(x.Args[i])) }
	// An operand that the call only borrows, as a method's receiver.
	recvU := func(i int) string { return e.under(e.recvOperand(x.Args[i]), e.typeOf(x.Args[i])) }
	t := e.typeOf(x)
	if len(x.Args) == 1 {
		if tup, ok := e.typeOf(x.Args[0]).(*types.Tuple); ok && tup.Len() > 1 {
			// copy(f()), delete(h()): the order pass gives the results
			// variables, except where it keeps an operand's own order
			// (the right of &&).
			return unsupported("a builtin's operands from one call's results", x)
		}
	}
	switch name {
	case "len", "cap":
		// Of an array or a pointer to one: the array's length, after the
		// operand's calls (a constant len without calls is a constant,
		// written as one before this rule).
		t := e.typeOf(x.Args[0])
		at := core(t)
		if tp, ok := types.Unalias(t).(*types.TypeParam); ok {
			if _, array := at.(*types.Array); array || seqElem(tp) != nil {
				pre, base := e.sequenceBase(x.Args[0], tp)
				return block(pre, fmt.Sprintf("gort::GoSeq::%s(%s)", name, readRoot(base)))
			}
		}
		if p, ok := at.(*types.Pointer); ok {
			at = core(p.Elem())
		}
		if a, ok := at.(*types.Array); ok {
			return fmt.Sprintf("{ let _ = %s; %disize }", arg(0), a.Len())
		}
		return recvU(0) + "." + name + "()"
	case "append":
		st := e.typeOf(x.Args[0])
		elem := core(st).(*types.Slice).Elem()
		if x.Ellipsis.IsValid() {
			src := recvU(1)
			mt := e.typeOf(x.Args[1])
			tp, isTP := types.Unalias(mt).(*types.TypeParam)
			switch {
			case isString(mt):
				// append([]byte, s...): the string's bytes, copied once.
				return e.wrap(fmt.Sprintf("%s.append_str(%s)", recvU(0), src), t)
			case isTP && e.isByteSeq(tp):
				// append([]byte, s...) where s is []byte or string.
				src = "GoBytes::to_bytes(&" + src + ")"
			}
			return e.wrap(fmt.Sprintf("%s.append_slice(&%s)", recvU(0), src), t)
		}
		written := argumentsMarked(x)
		var vals []string
		for i, a := range x.Args[1:] {
			vals = append(vals, written(i+1, bare(e.given(a, elem))))
		}
		return e.wrap(fmt.Sprintf("%s.append(&[%s])", recvU(0), strings.Join(vals, ", ")), t)
	case "copy":
		src := recvU(1)
		if isString(e.typeOf(x.Args[1])) {
			return fmt.Sprintf("copy_string(&%s, &%s)", recvU(0), src)
		}
		if tp, ok := types.Unalias(e.typeOf(x.Args[1])).(*types.TypeParam); ok && e.isByteSeq(tp) {
			// copy([]byte, s) where s is []byte or string.
			src = "GoBytes::to_bytes(&" + src + ")"
		}
		return fmt.Sprintf("gort::slice::copy(&%s, &%s)", recvU(0), src)
	case "delete":
		mt := core(e.typeOf(x.Args[0])).(*types.Map)
		return fmt.Sprintf("%s.delete(&%s)", recvU(0), e.given(x.Args[1], mt.Key())) + MapMark
	case "clear":
		return recvU(0) + ".clear()"
	case "close":
		return recvU(0) + ".close()"
	case "make":
		return e.makeBuiltin(x, t)
	case "new":
		if tv := e.facts.Types.Types[x.Args[0]]; !tv.IsType() {
			return "Ptr::new(" + e.convert(x.Args[0], core(t).(*types.Pointer).Elem()) + ")"
		}
		return "Ptr::<" + e.rustType(e.typeOf(x.Args[0])) + ">::new_zero()"
	case "panic":
		if isNilExpr(e, x.Args[0]) {
			return "panic(Iface::zero())"
		}
		return panicWith(e.expr(x.Args[0]), e.typeOf(x.Args[0]))
	case "recover":
		if e.fn == nil {
			return "gort::panic::recover(None)"
		}
		return "gort::panic::recover(recover_frame)"
	case "print", "println":
		written := argumentsMarked(x)
		var vals []string
		for i := range x.Args {
			vals = append(vals, written(i, printable(e.printed(e.recvOperand(x.Args[i]), e.typeOf(x.Args[i])))))
		}
		return fmt.Sprintf("go_print(&[%s] as &[&dyn gort::Printable], %v)", strings.Join(vals, ", "), name == "println")
	case "min", "max":
		written := argumentsMarked(x)
		vals := []string{}
		for i := range x.Args {
			vals = append(vals, written(i, e.convertValue(arg(i), e.typeOf(x.Args[i]), t)))
		}
		v := vals[0]
		for _, w := range vals[1:] {
			v = fmt.Sprintf("go_%s(%s, %s)", name, bare(v), bare(w))
		}
		return v
	case "complex":
		return fmt.Sprintf("%s::new(%s, %s)", e.rustType(t), arg(0), arg(1))
	case "real":
		return argU(0) + ".re"
	case "imag":
		return argU(0) + ".im"
	case "unsafe.Sizeof":
		// A constant unless type arguments decide it.
		return e.wrap(e.goSizeOf(e.typeOf(x.Args[0])), t)
	case "unsafe.Alignof":
		return e.wrap(e.goAlignOf(e.typeOf(x.Args[0])), t)
	case "unsafe.Offsetof":
		// A constant unless the struct's layout depends on type
		// arguments: then the sum, along the selector's embedded
		// fields, of each field's offset in Go's layout.
		sel := e.facts.Types.Selections[unparen(x.Args[0]).(*ast.SelectorExpr)]
		recv := sel.Recv()
		if p, ok := core(recv).(*types.Pointer); ok {
			// r.f of a pointer r: the field of the struct it points to.
			recv = p.Elem()
		}
		var offs []string
		for _, i := range sel.Index() {
			st := core(recv).(*types.Struct)
			var fs []string
			for j := 0; j <= i; j++ {
				fs = append(fs, fmt.Sprintf("(%s, %s)", e.goSizeOf(st.Field(j).Type()), e.goAlignOf(st.Field(j).Type())))
			}
			offs = append(offs, "gort::go_offset(&["+strings.Join(fs, ", ")+"])")
			recv = st.Field(i).Type()
		}
		return e.wrap(strings.Join(offs, " + "), t)
	case "unsafe.String":
		return fmt.Sprintf("GoString::from_raw(%s, %s)", e.builtinArg(x, 0), e.asInt(arg(1), x.Args[1]))
	case "unsafe.StringData":
		return fmt.Sprintf("%s.data()", arg(0))
	case "unsafe.Slice":
		return fmt.Sprintf("%s::from_raw_ptr(%s, %s)", e.runtimeType("Slice"), e.builtinArg(x, 0), e.asInt(arg(1), x.Args[1]))
	case "unsafe.SliceData":
		return fmt.Sprintf("%s::data(&%s)", e.runtimeType("Slice"), argU(0))
	case "unsafe.Add":
		return fmt.Sprintf("%s.add(%s)", arg(0), e.asInt(arg(1), x.Args[1]))
	}
	return unsupported("builtin "+name, x)
}

func (e *Emitter) sizeof(t types.Type) int64 {
	return types.SizesFor("gc", "amd64").Sizeof(t)
}

// goSizeOf is Go's size of a type, which a type argument may decide.
func (e *Emitter) goSizeOf(t types.Type) string {
	if facts.HasTypeParam(t) {
		return fmt.Sprintf("<%s as GoType>::go_type().size()", e.rustType(t))
	}
	return fmt.Sprintf("%dusize", e.sizeof(t))
}

// goAlignOf is Go's alignment of a type, which a type argument may
// decide. A Rust type's alignment is Go's: the largest of its parts',
// whatever order Rust lays them in.
func (e *Emitter) goAlignOf(t types.Type) string {
	if facts.HasTypeParam(t) {
		return fmt.Sprintf("std::mem::align_of::<%s>()", e.rustType(t))
	}
	return fmt.Sprintf("%dusize", types.SizesFor("gc", "amd64").Alignof(t))
}

// goSize is Go's size of a named type for its descriptor. A generic
// struct or array type's depends on its type arguments: the runtime
// works it out from the type's parts.
func (e *Emitter) goSize(n *types.Named) string {
	if len(facts.TypeParamsOf(n)) > 0 && runtimeStruct(n) == nil {
		switch n.Underlying().(type) {
		case *types.Struct, *types.Array:
			return "gort::SIZE_FROM_PARTS"
		}
		// A slice, a map, a pointer: the same size whatever T is.
		return fmt.Sprintf("%d", e.sizeof(n.Underlying()))
	}
	return fmt.Sprintf("%d", e.sizeof(n))
}

// makeBuiltin is make of a slice, map or channel.
func (e *Emitter) makeBuiltin(x *ast.CallExpr, t types.Type) string {
	n := func(i int) string {
		if i >= len(x.Args) {
			return ""
		}
		return bare(e.asInt(e.expr(x.Args[i]), x.Args[i]))
	}
	// The value's type is written out: nothing around a make tells Rust
	// what it makes.
	var v string
	switch u := core(t).(type) {
	case *types.Slice:
		if len(x.Args) < 3 {
			// The length, evaluated once, is the capacity too.
			v = fmt.Sprintf("%s::<%s>::make_len(%s)", e.runtimeType("Slice"), e.rustType(u.Elem()), n(1))
			break
		}
		v = fmt.Sprintf("%s::<%s>::make(%s, %s)", e.runtimeType("Slice"), e.rustType(u.Elem()), n(1), n(2))
	case *types.Map:
		v = fmt.Sprintf("%s::<%s, %s>::new()", e.runtimeType("Map"), e.rustType(u.Key()), e.rustType(u.Elem()))
		if hint := n(1); hint != "" && !isSimple(hint) && e.facts.Types.Types[x.Args[1]].Value == nil {
			// The size hint is evaluated, and a map grows as it needs.
			v = fmt.Sprintf("{ let _ = %s; %s }", hint, v)
		}
	case *types.Chan:
		c := n(1)
		if c == "" {
			c = "0"
		}
		v = fmt.Sprintf("Chan::<%s>::new(%s)", e.rustType(u.Elem()), c)
		v += chanDirection(u)
	default:
		return unsupported("make", x)
	}
	return e.wrap(v, t)
}

// printed is what print and println show of a value: its underlying one,
// or for a value of a type parameter what its type argument's kind shows.
func (e *Emitter) printed(v string, t types.Type) string {
	if tp, ok := types.Unalias(t).(*types.TypeParam); ok && coreType(tp) == nil {
		return "gort::print::Dyn(" + e.convertValue(v, t, types.Universe.Lookup("any").Type()) + ")"
	}
	return e.under(v, t)
}

func printable(v string) string {
	return "&" + v + " as &dyn gort::Printable"
}

// ---- Composite literals (4.2).

func (e *Emitter) composite(x *ast.CompositeLit, t types.Type) string {
	if p, ok := core(t).(*types.Pointer); ok {
		// An element &T{...} written {...} in a literal of pointers, of
		// the element type, which may be a defined pointer type.
		return e.wrap(e.newLiteral(x, p.Elem()), t)
	}
	switch u := core(t).(type) {
	case *types.Struct:
		return e.structLit(x, t, u)
	case *types.Slice:
		pre, elems := e.elements(x, u.Elem(), -1)
		if len(x.Elts) == 0 {
			return e.wrap(fmt.Sprintf("%s::<%s>::make(0, 0)", e.runtimeType("Slice"), e.rustType(u.Elem())), t)
		}
		return block(pre, e.wrap(e.runtimeType("Slice")+"::from(vec!["+listed(x, elems)+"])", t))
	case *types.Array:
		if u.Len() == 0 {
			// Nothing in it tells Rust its element type.
			return e.wrap(fmt.Sprintf("([] as [%s; 0])", e.rustType(u.Elem())), t)
		}
		if int64(len(x.Elts)) < u.Len() {
			return e.wrap(e.arrayFill(x, u), t)
		}
		pre, elems := e.elements(x, u.Elem(), u.Len())
		return block(pre, e.wrap("["+listed(x, elems)+"]", t))
	case *types.Map:
		var kvs []string
		for i, el := range x.Elts {
			kv := el.(*ast.KeyValueExpr)
			element := e.element
			if i > 0 {
				element = e.givenElement
			}
			entry := fmt.Sprintf("(%s, %s)", element(kv.Key, u.Key()), element(kv.Value, u.Elem()))
			kvs = append(kvs, listItem(el, entry))
		}
		if len(kvs) == 0 {
			return e.wrap(fmt.Sprintf("%s::<%s, %s>::new()", e.runtimeType("Map"), e.rustType(u.Key()), e.rustType(u.Elem())), t)
		}
		return e.wrap(e.runtimeType("Map")+"::from(vec!["+listed(x, kvs)+"])", t)
	}
	return unsupported("composite literal", x)
}

// arrayFill is an array literal that gives fewer elements than the
// array has: an array of zeros, then each given element stored at its
// index in the literal's order, which is the order Go evaluates them in.
// The zeros are not written out one by one: [1 << 20]byte{42} is one
// element.
func (e *Emitter) arrayFill(x *ast.CompositeLit, u *types.Array) string {
	zeros := fmt.Sprintf("[%s; %d]", e.zeroValue(u.Elem()), u.Len())
	if len(x.Elts) == 0 {
		return zeros
	}
	a := e.fresh("a")
	pre := []string{fmt.Sprintf("let mut %s = %s;", a, zeros)}
	next := int64(0)
	for _, el := range x.Elts {
		v := el
		if kv, ok := el.(*ast.KeyValueExpr); ok {
			next, _ = constIndex(e.facts.Types.Types[kv.Key].Value)
			v = kv.Value
		}
		store := fmt.Sprintf("%s[%d] = %s;\n", a, next, e.givenElement(v, u.Elem()))
		pre = append(pre, commentMark(el.Pos())+store+trailingMark(el.Pos(), el.End()))
		next++
	}
	return block(append(pre, commentMark(x.Rbrace)), a)
}

const mostOnGoStack = 64 << 10

func (e *Emitter) filledInPlace(t types.Type) bool {
	if facts.HasTypeParam(t) || runtimeStruct(t) != nil || e.sizeof(t) <= mostOnGoStack {
		return false
	}
	switch core(t).(type) {
	case *types.Struct, *types.Array:
		return true
	}
	return false
}

func (e *Emitter) newLiteral(x *ast.CompositeLit, t types.Type) string {
	if !e.filledInPlace(t) {
		return "Ptr::new(" + e.composite(x, t) + ")"
	}
	p := e.fresh("p")
	pre := []string{fmt.Sprintf("let %s = Ptr::<%s>::new_zero();\n", p, e.rustType(t))}
	return block(append(pre, e.fill(x, t, p, "")...), commentMark(x.Rbrace)+p)
}

func (e *Emitter) boxedLiteral(x *ast.CompositeLit, t types.Type) string {
	b := e.fresh("b")
	pre := []string{fmt.Sprintf("let mut %s: Box<%s> = Zero::zero();\n", b, e.rustType(t))}
	return block(append(pre, e.fill(x, t, "", "*"+b)...), commentMark(x.Rbrace)+b)
}

func (e *Emitter) fill(x *ast.CompositeLit, t types.Type, root, path string) []string {
	if len(x.Elts) == 0 {
		return nil
	}
	put := func(el, value ast.Expr, t types.Type, path string) []string {
		if cl, ok := unparen(value).(*ast.CompositeLit); ok && e.filledInPlace(t) && types.Identical(t, e.literalType(cl, t)) {
			return e.fill(cl, t, root, path)
		}
		store := e.writePlace(root, path, e.element(value, t)) + ";\n"
		return []string{commentMark(el.Pos()) + store + trailingMark(el.Pos(), el.End())}
	}
	var out []string
	switch u := core(t).(type) {
	case *types.Struct:
		for i, el := range facts.NestedElts(x, u, e.pkg) {
			value := el
			if kv, ok := el.(*ast.KeyValueExpr); ok {
				i = fieldNamed(u, kv.Key.(*ast.Ident).Name)
				value = kv.Value
			}
			if u.Field(i).Name() == "_" {
				out = append(out, "let _ = "+e.element(value, u.Field(i).Type())+";\n")
				continue
			}
			out = append(out, put(el, value, u.Field(i).Type(), stepsFrom(path)+fieldStep(t, u, i))...)
		}
	case *types.Array:
		if int64(len(x.Elts)) == u.Len() {
			return []string{e.writePlace(root, path, e.composite(x, t)) + ";\n"}
		}
		next := int64(0)
		for _, el := range x.Elts {
			value := el
			if kv, ok := el.(*ast.KeyValueExpr); ok {
				next, _ = constIndex(e.facts.Types.Types[kv.Key].Value)
				value = kv.Value
			}
			out = append(out, put(el, value, u.Elem(), fmt.Sprintf("%s[%d]", stepsFrom(e.under(path, t)), next))...)
			next++
		}
	}
	return out
}

func (e *Emitter) literalType(x *ast.CompositeLit, omitted types.Type) types.Type {
	if x.Type == nil {
		return omitted
	}
	return e.typeOf(x)
}

func panicWith(v string, t types.Type) string {
	return "panic(" + boxedText(bare(v), t) + ")"
}

func fieldNamed(st *types.Struct, name string) int {
	for i := range st.NumFields() {
		if st.Field(i).Name() == name {
			return i
		}
	}
	panic("rules: a struct literal names a field its type does not have: " + name)
}

func listItem(el ast.Expr, text string) string {
	return commentMark(el.Pos()) + text + ",\n" + trailingMark(el.Pos(), el.End())
}

func listed(x *ast.CompositeLit, items []string) string {
	return "\n" + strings.Join(items, "") + commentMark(x.Rbrace)
}

// fieldValue sets a field in a struct literal, by the field's name alone
// when the value is a variable with that name.
func fieldValue(st *types.Struct, i int, v string) string {
	name := fieldIdent(st, i)
	value, marks := cutPlainMarks(v)
	if value != name {
		return name + ": " + v
	}
	if marks != "" {
		marks += FieldMark
	}
	return value + marks
}

// fieldElement is the value of a field of a struct literal of type t. The
// literal's Rust names a generic struct without its type arguments.
func (e *Emitter) fieldElement(x ast.Expr, t, field types.Type) string {
	if n, ok := types.Unalias(t).(*types.Named); ok && n.TypeArgs().Len() > 0 {
		return e.element(x, field)
	}
	return e.givenElement(x, field)
}

// element is one element of a composite literal; an element literal may
// omit its type.
func (e *Emitter) element(x ast.Expr, t types.Type) string {
	if cl, ok := x.(*ast.CompositeLit); ok && cl.Type == nil {
		return e.composite(cl, t)
	}
	return bare(e.convert(x, t))
}

// givenElement is element where the Rust around it has the type, as it has
// from a list's first element on.
func (e *Emitter) givenElement(x ast.Expr, t types.Type) string {
	if cl, ok := x.(*ast.CompositeLit); ok && cl.Type == nil {
		return e.composite(cl, t)
	}
	return bare(e.given(x, t))
}

// elements lays out a slice or array literal's elements by index; an
// array's missing elements are zero. Elements whose keys put them out of
// source order are evaluated first, in source order, into temporaries,
// as Go evaluates a literal's elements.
func (e *Emitter) elements(x *ast.CompositeLit, elem types.Type, n int64) ([]string, []string) {
	byIndex := map[int64]string{}
	var max, next int64
	inOrder := true
	for _, el := range x.Elts {
		if kv, ok := el.(*ast.KeyValueExpr); ok {
			idx, _ := constIndex(e.facts.Types.Types[kv.Key].Value)
			inOrder = inOrder && idx >= next
			next = idx
		}
		next++
	}
	var pre []string
	next = 0
	for _, el := range x.Elts {
		v := el
		if kv, ok := el.(*ast.KeyValueExpr); ok {
			k := e.facts.Types.Types[kv.Key].Value
			idx, _ := constIndex(k)
			next = idx
			v = kv.Value
		}
		element := e.element
		if next > 0 {
			element = e.givenElement
		}
		val := element(v, elem)
		if !inOrder && !isSimple(val) {
			t := e.fresh("e")
			pre = append(pre, fmt.Sprintf("let %s = %s;", t, bare(val)))
			val = t
		}
		byIndex[next] = listItem(el, val)
		next++
		if next > max {
			max = next
		}
	}
	if n < 0 {
		n = max
	}
	out := make([]string, n)
	for i := int64(0); i < n; i++ {
		if v, ok := byIndex[i]; ok {
			out[i] = v
		} else if i > 0 {
			out[i] = e.unset(elem) + ",\n"
		} else {
			out[i] = e.zeroValue(elem) + ",\n"
		}
	}
	return pre, out
}

// structLit is T{f: v}: every field present, the unnamed ones zero. The
// fields are written in the literal's order, the order Rust evaluates
// them in, as Go does. A promoted field is written in a literal of the
// embedded field that has it.
func (e *Emitter) structLit(x *ast.CompositeLit, t types.Type, st *types.Struct) string {
	if _, ok := types.Unalias(t).(*types.TypeParam); ok {
		// A literal of a type parameter whose core type is a struct: the
		// unnamed struct's, reshaped (4.8).
		return e.wrap(e.structLit(x, st, st), t)
	}
	if base := runtimeStruct(t); base != nil {
		return e.wrap(e.structLit(x, base, st), t)
	}
	var fields []string
	for i, el := range facts.NestedElts(x, st, e.pkg) {
		if kv, ok := el.(*ast.KeyValueExpr); ok {
			name := kv.Key.(*ast.Ident).Name
			for j := 0; j < st.NumFields(); j++ {
				if st.Field(j).Name() == name {
					fields = append(fields, listItem(el, fieldValue(st, j, e.fieldElement(kv.Value, t, st.Field(j).Type()))))
				}
			}
			continue
		}
		ft := st.Field(i).Type()
		if st.Field(i).Name() == "_" {
			// A blank field is not set: Go evaluates the element and
			// stores nothing, so the field stays zero.
			v := e.zeroValue(ft)
			if tv, ok := e.facts.Types.Types[el]; !ok || tv.Value == nil {
				v = "{ let _ = " + e.element(el, ft) + "; " + v + " }"
			}
			fields = append(fields, listItem(el, fieldIdent(st, i)+": "+v))
			continue
		}
		fields = append(fields, listItem(el, fieldValue(st, i, e.fieldElement(el, t, ft))))
	}
	name := e.rustType(t)
	if name == "()" {
		return "()"
	}
	if i := strings.Index(name, "<"); i >= 0 {
		// The type arguments, which fields left zero do not give.
		name = name[:i] + "::" + name[i:]
	}
	if len(fields) < st.NumFields() {
		// The fields the literal leaves out are zero.
		fields = append(fields, commentMark(x.Rbrace)+"..Zero::zero()\n")
		return name + " {\n" + strings.Join(fields, "") + "}"
	} else if n, ok := types.Unalias(t).(*types.Named); ok && len(unusedTypeParams(n.Origin(), n.Origin().Underlying().(*types.Struct))) > 0 {
		fields = append(fields, phantomField+": std::marker::PhantomData,\n")
	}
	return name + " {" + listed(x, fields) + "}"
}

// constIndex is a constant index of a keyed array or slice element.
func constIndex(v constant.Value) (int64, bool) {
	if v == nil {
		return 0, false
	}
	return constant.Int64Val(constant.ToInt(v))
}

// sizeOrZero is Go's size of a type, or 0 when it depends on type
// arguments.
func (e *Emitter) sizeOrZero(t types.Type) int64 {
	if facts.HasTypeParam(t) {
		return 0
	}
	return e.sizeof(t)
}

// builtinArg is a builtin's argument as its parameter's type, which
// go/types records for the call: unsafe.String(nil, 0)'s nil is a *byte.
func (e *Emitter) builtinArg(x *ast.CallExpr, i int) string {
	if sig, ok := e.typeOf(x.Fun).(*types.Signature); ok && i < sig.Params().Len() {
		return e.convert(x.Args[i], sig.Params().At(i).Type())
	}
	return e.expr(x.Args[i])
}
