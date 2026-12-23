package rules

import (
	"fmt"
	"go/ast"
	"go/types"
	"sort"
	"strconv"
	"strings"

	"go2rust/facts"
)

// ---- Type descriptors (translation_rules.md 4.6).

func (e *Emitter) metadataName(n *types.Named) string {
	name := e.objName(n.Obj())
	var params []string
	for _, tp := range facts.TypeParamsOf(n) {
		params = append(params, tparamName(tp)+": ["+e.bound(tp)+"]")
	}
	if len(params) == 0 {
		return name
	}
	return name + "<" + strings.Join(params, ", ") + ">"
}

func originalName(rust, goName string) string {
	if rust == goName {
		return ""
	}
	return " as " + strconv.Quote(goName)
}

func (e *Emitter) metadataHeader(n *types.Named) string {
	compare := "plain"
	switch {
	case types.Comparable(n):
		compare = "comparable"
	case len(facts.TypeParamsOf(n)) > 0 && comparableShape(n):
		compare = "instance"
	}
	return fmt.Sprintf("%s, %q, %s, %s%s", e.descriptorName(n), descriptorPkgPath(n), e.goSize(n), compare, originalName(e.objName(n.Obj()), n.Obj().Name()))
}

func (e *Emitter) fieldRow(st *types.Struct, i int) string {
	f := st.Field(i)
	name := fieldIdent(st, i)
	tag := ""
	if st.Tag(i) != "" {
		tag = " => " + strconv.Quote(st.Tag(i))
	}
	if f.Name() == "_" {
		return fmt.Sprintf("        [blank %s: %s%s],\n", name, e.rustType(f.Type()), tag)
	}
	visibility := "private"
	if f.Exported() {
		visibility = "exported"
	}
	if f.Embedded() {
		visibility += " [embedded]"
	}
	return fmt.Sprintf("        %s %s: %s%s%s,\n", visibility, name, e.rustType(f.Type()), originalName(name, f.Name()), tag)
}

func (e *Emitter) goTypeImpls(n *types.Named) string {
	// A generic type's methods, seen through the type instantiated with
	// its own parameters: their signatures then name the declaration's
	// type parameters, which the impls have, and not the ones each
	// method's receiver names (func (p *Pair[A, B]) Key() A).
	var base types.Type = n
	if tps := n.TypeParams(); tps.Len() > 0 && n.TypeArgs().Len() == 0 {
		targs := make([]types.Type, tps.Len())
		for i := range targs {
			targs[i] = tps.At(i)
		}
		if inst, err := types.Instantiate(nil, n, targs, false); err == nil {
			base = inst
		}
	}
	values := types.NewMethodSet(base)
	pointers := types.NewMethodSet(types.NewPointer(base))
	var methods []*types.Selection
	for i := 0; i < pointers.Len(); i++ {
		sel := pointers.At(i)
		if !describedMethod(sel.Obj().(*types.Func)) {
			continue
		}
		methods = append(methods, sel)
	}
	sort.Slice(methods, func(i, j int) bool {
		a, b := methods[i].Obj().(*types.Func), methods[j].Obj().(*types.Func)
		if opaqueMethod(a) != opaqueMethod(b) {
			return !opaqueMethod(a)
		}
		return strconv.Quote(descriptorKey(a)) < strconv.Quote(descriptorKey(b))
	})
	var b strings.Builder
	for _, sel := range methods {
		m := sel.Obj()
		b.WriteString(e.methodRow(sel, values.Lookup(m.Pkg(), m.Name())))
	}
	return b.String()
}

func describedMethod(m *types.Func) bool {
	if !m.Exported() && m.Pkg() != nil && NativePackage(m.Pkg().Path()) {
		return false
	}
	return m.Signature().TypeParams().Len() == 0
}

func opaqueMethod(m *types.Func) bool {
	sig := m.Type().(*types.Signature)
	return sig.Params().Len() > 12 || sig.Results().Len() > 12
}

func (e *Emitter) methodRow(ptr, value *types.Selection) string {
	m := ptr.Obj().(*types.Func)
	sig := m.Type().(*types.Signature)
	var params, args []string
	for i := 0; i < sig.Params().Len(); i++ {
		a := fmt.Sprintf("a%d_", i)
		params = append(params, a+": "+e.paramType(sig, i))
		args = append(args, a)
	}
	kind, path := "pointer", ""
	switch {
	case value != nil && len(value.Index()) == 1:
		kind = "value"
	case value != nil:
		kind = "promoted"
		path = " => { |v_| " + e.selectedCall(value, nil, "v_", args) + ", |p_| " + e.selectedCall(ptr, nil, "p_", args) + " }"
	case len(ptr.Index()) > 1:
		path = " => { |p_| " + e.selectedCall(ptr, nil, "p_", args) + " }"
	}
	if opaqueMethod(m) {
		kind += " [opaque]"
	}
	name := ident(m.Name())
	return fmt.Sprintf("    %s %s%s(%s) -> %s = %q%s;\n", kind, name, originalName(name, m.Name()), strings.Join(params, ", "), e.tupleType(sig.Results()), descriptorKey(m), path)
}

// descriptorName is the name %T and reflect print for a named type, as a
// Rust expression: main.Pair[string,int] for an instance of a generic
// type, spelled by a closure the runtime calls when it first describes
// the instance.
func (e *Emitter) descriptorName(n *types.Named) string {
	tps := facts.TypeParamsOf(n)
	if len(tps) == 0 {
		return fmt.Sprintf("%q", e.reflectName(n))
	}
	var args []string
	for _, tp := range tps {
		args = append(args, fmt.Sprintf("<%s as GoType>::go_type().name", tparamName(tp)))
	}
	base := e.reflectName(n)
	if i := strings.Index(base, "["); i >= 0 {
		base = base[:i]
	}
	// A generic type declared in a generic function: the function's
	// type arguments, then its own, as gc names it (main.T[int;string]).
	if outer := len(tps) - n.TypeParams().Len(); outer > 0 && n.TypeParams().Len() > 0 {
		return fmt.Sprintf("|| format!(\"%s[{};{}]\", [%s].join(\",\"), [%s].join(\",\"))", base, strings.Join(args[:outer], ", "), strings.Join(args[outer:], ", "))
	}
	return fmt.Sprintf("|| format!(\"%s[{}]\", [%s].join(\",\"))", base, strings.Join(args, ", "))
}

// descriptorPkgPath is reflect's PkgPath of a named type: "main" for a
// type of package main, "" for a predeclared one.
func descriptorPkgPath(n *types.Named) string {
	p := n.Obj().Pkg()
	switch {
	case p == nil:
		return ""
	case p.Name() == "main":
		return "main"
	}
	return p.Path()
}

// wrapperName names the wrapper of one method of T or *T.
func wrapperName(typeName, ptr, method string) string {
	if ptr == "*" {
		return "__" + typeName + "_ptr_" + method
	}
	return "__" + typeName + "_" + method
}

// methodWrapper writes the function an interface calls for one method:
// it takes the receiver out of the box, follows embedded fields for a
// promoted method, and calls the method.
func (e *Emitter) methodWrapper(sel *types.Selection, rustSelf, ptr, name, tparams, args string) (string, string) {
	m := sel.Obj().(*types.Func)
	sig := m.Type().(*types.Signature)
	var ps, as, ts []string
	for i := 0; i < sig.Params().Len(); i++ {
		a := fmt.Sprintf("a%d_", i)
		t := e.paramType(sig, i)
		ps = append(ps, a+": "+t)
		ts = append(ts, t)
		as = append(as, a)
	}
	res := e.tupleType(sig.Results())
	fnType := fmt.Sprintf("fn(&gort::Val%s) -> %s", prefixComma(ts), res)
	body := e.selectedCall(sel, nil, fmt.Sprintf("*r_.downcast_ref::<%s>().unwrap()", rustSelf), as)
	w := fmt.Sprintf("fn %s%s(r_: &gort::Val%s) -> %s {\n    %s\n}\n", wrapperName(name, ptr, m.Name()), tparams, prefixComma(ps), res, body)
	return w, fnType
}

// selectedCall calls the method a selection names on recv, a value of
// the selection's receiver type (a Ptr for a pointer type): it follows
// the embedded fields to the method's receiver, as a Ptr or a value as
// the method wants it, then calls the method with args.
func (e *Emitter) selectedCall(sel *types.Selection, id *ast.Ident, recv string, args []string) string {
	m := sel.Obj().(*types.Func)
	sig := m.Type().(*types.Signature)
	// The receiver at the end of the embedded path: a Ptr to t when isPtr,
	// else a t. Through a pointer, an embedded struct is a place, and the
	// path projects to it, as a selector does: a pointer method promoted
	// from it must change the outer object, not a copy.
	var t types.Type = sel.Recv()
	p, isPtr := core(t).(*types.Pointer)
	if isPtr {
		t = p.Elem()
	}
	// A receiver written as a dereference, *r…, takes parentheses
	// before anything follows it.
	operand := func(r string) string {
		if strings.HasPrefix(r, "*") {
			return "(" + r + ")"
		}
		return r
	}
	path := sel.Index()[:len(sel.Index())-1]
	for _, i := range path {
		st := core(t).(*types.Struct)
		ft := st.Field(i).Type()
		p, fieldIsPtr := core(ft).(*types.Pointer)
		switch {
		case isPtr && !fieldIsPtr:
			recv = fmt.Sprintf("%s.project(|v_| &mut v_.%s)", operand(recv), fieldIdent(st, i))
		case isPtr:
			recv = fmt.Sprintf("%s.with(|v_| v_.%s)", operand(recv), fieldIdent(st, i))
		default:
			recv = fmt.Sprintf("%s.%s", operand(recv), fieldIdent(st, i))
		}
		t = ft
		if fieldIsPtr {
			t = p.Elem()
		}
		isPtr = isPtr || fieldIsPtr
	}
	if isInterface(sig.Recv().Type()) {
		// Promoted from an embedded interface field, through that
		// field's own interface type; or a method of a type parameter's
		// constraint, called through the value in an interface, whose
		// descriptor has its methods.
		if isPtr {
			recv = operand(recv) + ".load()"
		}
		static := t
		if isTypeParam(t) {
			recv = "Iface::new(" + recv + ")"
			static = types.NewInterfaceType(nil, nil)
		}
		return e.ifaceCall(static, m, operand(recv), args)
	}
	_, wantPtr := sig.Recv().Type().(*types.Pointer)
	switch {
	case wantPtr && !isPtr:
		// A pointer method of a value in a box: Go never puts one in T's
		// method set, only in *T's, where the receiver is already a Ptr.
		recv = "Ptr::new(" + recv + ")"
	case !wantPtr && isPtr && len(path) == 0:
		// The wrapper Go makes for *T's method set, which panics as
		// runtime.panicwrap does when the pointer is nil.
		owner := types.Unalias(sig.Recv().Type()).(*types.Named).Obj()
		pkg := "main"
		if m.Pkg() != nil && m.Pkg().Name() != "main" {
			pkg = m.Pkg().Path()
		}
		recv = fmt.Sprintf("%s.load_receiver(%q, %q)", operand(recv), pkg+"."+owner.Name()+"."+m.Name(), owner.Name())
	case !wantPtr && isPtr:
		recv = operand(recv) + ".load()"
	}
	return fmt.Sprintf("%s(%s)", e.methodName(m, id), strings.Join(append([]string{recv}, args...), ", "))
}

// kindOf is a named type's reflect kind.
func kindOf(t types.Type) string {
	switch u := core(t).(type) {
	case *types.Basic:
		switch u.Kind() {
		case types.Bool:
			return "Bool"
		case types.Int:
			return "Int"
		case types.Int8:
			return "Int8"
		case types.Int16:
			return "Int16"
		case types.Int32:
			return "Int32"
		case types.Int64:
			return "Int64"
		case types.Uint:
			return "Uint"
		case types.Uint8:
			return "Uint8"
		case types.Uint16:
			return "Uint16"
		case types.Uint32:
			return "Uint32"
		case types.Uint64:
			return "Uint64"
		case types.Uintptr:
			return "Uintptr"
		case types.Float32:
			return "Float32"
		case types.Float64:
			return "Float64"
		case types.Complex64:
			return "Complex64"
		case types.Complex128:
			return "Complex128"
		case types.String:
			return "String"
		case types.UnsafePointer:
			return "UnsafePointer"
		}
	case *types.Struct:
		return "Struct"
	case *types.Slice:
		return "Slice"
	case *types.Array:
		return "Array"
	case *types.Map:
		return "Map"
	case *types.Pointer:
		return "Pointer"
	case *types.Chan:
		return "Chan"
	case *types.Signature:
		return "Func"
	case *types.Interface:
		return "Interface"
	}
	return "Invalid"
}

// typeParts describes the parts of a type reflect reads: a struct's
// fields, the element of a pointer, slice, array, map or channel, a map's
// key, what reflect does to a slice, map or channel, and a func type's
// signature.
func (e *Emitter) typeParts(t types.Type) string {
	switch u := core(t).(type) {
	case *types.Pointer:
		return "gort::Parts::Elem(<" + e.rustType(u.Elem()) + " as GoType>::go_type)"
	case *types.Slice:
		return "gort::Parts::slice::<" + e.rustType(u.Elem()) + ">()"
	case *types.Array:
		return fmt.Sprintf("gort::Parts::array::<%s, %d>()", e.rustType(u.Elem()), u.Len())
	case *types.Map:
		return fmt.Sprintf("gort::Parts::map::<%s, %s>()", e.rustType(u.Key()), e.rustType(u.Elem()))
	case *types.Chan:
		parts := map[types.ChanDir]string{types.SendRecv: "chan", types.RecvOnly: "recv_chan", types.SendOnly: "send_chan"}[u.Dir()]
		return "gort::Parts::" + parts + "::<" + e.rustType(u.Elem()) + ">()"
	case *types.Signature:
		// A named func type's parameters, results and calls are its
		// underlying type's.
		return "gort::Parts::func::<" + e.rustType(u) + ">()"
	}
	return "gort::Parts::None"
}

// anonStructDecl declares an unnamed struct shape: a struct generic over
// its fields' types but its fixed fields', T0, T1, …, with its zero
// value, equality where the types compare, and descriptor, whose name
// and layout the runtime makes from the type arguments'
// (describe_struct); and the methods promoted from its fixed fields,
// for interfaces, as a named type's (goTypeImpls).
func (e *Emitter) anonStructDecl(st *types.Struct) string {
	var b strings.Builder
	name := e.anonStruct(st)
	var tps, bounds, fields, ftypes, cmp, fieldDescs, nameArgs []string
	// %T's name, struct { a int; b string }, with each field's type
	// filled in when the instance is described: braces doubled for
	// format!, but in the {} for each type.
	brace := strings.NewReplacer("{", "{{", "}", "}}")
	var nameFmt strings.Builder
	nameFmt.WriteString("struct {{ ")
	for i := 0; i < st.NumFields(); i++ {
		f := st.Field(i)
		ft := e.rustType(f.Type())
		if !fixedField(st, i) {
			ft = fmt.Sprintf("T%d", i)
			tps = append(tps, ft)
			bounds = append(bounds, ft+": GoValue")
		}
		ftypes = append(ftypes, ft)
		fi := fieldIdent(st, i)
		fields = append(fields, fi)
		if f.Name() != "_" {
			cmp = append(cmp, fi+": "+ft)
		}
		fieldDescs = append(fieldDescs, fmt.Sprintf("gort::Field::new::<%s>(%q, std::mem::offset_of!(Self, %s), %v, %v, %q)", ft, f.Name(), fi, f.Exported(), f.Embedded(), st.Tag(i)))
		if i > 0 {
			nameFmt.WriteString("; ")
		}
		if !f.Embedded() {
			nameFmt.WriteString(brace.Replace(f.Name()) + " ")
		}
		nameFmt.WriteString("{}")
		if tag := st.Tag(i); tag != "" {
			nameFmt.WriteString(" " + brace.Replace(strconv.Quote(tag)))
		}
		nameArgs = append(nameArgs, fmt.Sprintf("<%s as GoType>::go_type().name", ft))
	}
	nameFmt.WriteString(" }}")
	fmtLit := rustStrLit(nameFmt.String())
	params, tparams, args := "", "", ""
	if len(tps) > 0 {
		params = "<" + strings.Join(tps, ", ") + ">"
		tparams = "<" + strings.Join(bounds, ", ") + ">"
		args = params
	}
	self := name + params
	fmt.Fprintf(&b, "#[derive(Clone, Copy)]\n#[repr(C)]\npub struct %s {\n", self)
	for i := range fields {
		fmt.Fprintf(&b, "    pub %s: %s,\n", fields[i], ftypes[i])
	}
	b.WriteString("}\n")
	// A fixed field of a type Go cannot compare makes every instance
	// incomparable; any other field's type decides for each instance.
	compare := " compare { " + strings.Join(cmp, ", ") + " }"
	for i := 0; i < st.NumFields(); i++ {
		if fixedField(st, i) && !types.Comparable(st.Field(i).Type()) {
			compare = ""
		}
	}
	parts := ""
	if len(tps) > 0 {
		parts = " parts"
	}
	fmt.Fprintf(&b, "go_struct!(%s%s { %s }%s);\n", self, parts, strings.Join(fields, ", "), compare)
	var tables [2]string
	var wrappers strings.Builder
	// Each table's receiver type, for the method expressions.
	recvSelf := [2]string{"Self", "Ptr<Self>"}
	for k, ptr := range []string{"", "*"} {
		var t types.Type = st
		rustSelf := self
		if ptr == "*" {
			t = types.NewPointer(st)
			rustSelf = "Ptr<" + self + ">"
		}
		ms := types.NewMethodSet(t)
		var entries []string
		for i := 0; i < ms.Len(); i++ {
			sel := ms.At(i)
			if !describedMethod(sel.Obj().(*types.Func)) {
				continue
			}
			if !fixedField(st, sel.Index()[0]) {
				return unsupported("a method promoted through an embedded type declared in a function or generic", st)
			}
			w, sig := e.methodWrapper(sel, rustSelf, ptr, name, tparams, args)
			wrappers.WriteString(w)
			wname := wrapperName(name, ptr, sel.Obj().Name())
			if args != "" {
				wname += "::" + args
			}
			entries = append(entries, methodEntry(sel.Obj().(*types.Func), recvSelf[k], wname, sig))
		}
		sort.Strings(entries)
		tables[k] = strings.Join(entries, ", ")
	}
	fmt.Fprintf(&b, "impl%s GoType for %s {\n    fn go_type() -> &'static gort::Type {\n        gort::describe_struct::<Self>(|| format!(%s, %s), || vec![%s], || vec![%s])\n    }\n    fn ptr_methods() -> Vec<gort::Method> {\n        vec![%s]\n    }\n}\n",
		tparams, self, fmtLit, strings.Join(nameArgs, ", "), tables[0], strings.Join(fieldDescs, ", "), tables[1])
	b.WriteString(wrappers.String())
	return b.String()
}

// methodEntry is a method's entry in a descriptor's table: its key and
// wrapper, with the receiver type for reflect's method expressions; past
// the twelve parameters or results function types go to, an entry
// reflect cannot make values of.
func methodEntry(m *types.Func, recv, wrapper, sig string) string {
	if opaqueMethod(m) {
		return fmt.Sprintf("gort::Method::opaque(%q, %s as %s)", descriptorKey(m), wrapper, sig)
	}
	return fmt.Sprintf("gort::Method::of::<%s, _>(%q, %s as %s)", recv, descriptorKey(m), wrapper, sig)
}

// descriptorKey is a method's key in its type's descriptor: methodKey,
// or the name alone when the signature mentions the type's own type
// parameters, which a generic impl cannot spell for each instance; the
// runtime then matches the method by name.
func descriptorKey(m *types.Func) string {
	sig := m.Type().(*types.Signature)
	if sig.RecvTypeParams().Len() > 0 && (hasTypeParam(sig.Params()) || hasTypeParam(sig.Results())) {
		return keyID(m)
	}
	return methodKey(m)
}

// reflectName is a type as reflect and %T print it: packages by name,
// struct { A int; B string }, interface { M() }, type arguments as
// [string,int].
func (e *Emitter) reflectName(t types.Type) string {
	switch t := types.Unalias(t).(type) {
	case *types.Named:
		s := t.Obj().Name()
		if t.Obj().Pkg() != nil {
			s = t.Obj().Pkg().Name() + "." + s
		}
		if t.TypeArgs().Len() > 0 {
			var args []string
			for i := 0; i < t.TypeArgs().Len(); i++ {
				args = append(args, e.reflectName(t.TypeArgs().At(i)))
			}
			s += "[" + strings.Join(args, ",") + "]"
		}
		return s
	case *types.Pointer:
		return "*" + e.reflectName(t.Elem())
	case *types.Slice:
		return "[]" + e.reflectName(t.Elem())
	case *types.Array:
		return fmt.Sprintf("[%d]%s", t.Len(), e.reflectName(t.Elem()))
	case *types.Map:
		return "map[" + e.reflectName(t.Key()) + "]" + e.reflectName(t.Elem())
	case *types.Chan:
		switch t.Dir() {
		case types.SendOnly:
			return "chan<- " + e.reflectName(t.Elem())
		case types.RecvOnly:
			return "<-chan " + e.reflectName(t.Elem())
		}
		return "chan " + e.reflectName(t.Elem())
	case *types.Signature:
		return "func" + e.reflectSig(t)
	case *types.Struct:
		if t.NumFields() == 0 {
			return "struct {}"
		}
		var fs []string
		for i := 0; i < t.NumFields(); i++ {
			f := t.Field(i)
			s := f.Name() + " " + e.reflectName(f.Type())
			if f.Embedded() {
				s = e.reflectName(f.Type())
			}
			if tag := t.Tag(i); tag != "" {
				s += " " + strconv.Quote(tag)
			}
			fs = append(fs, s)
		}
		return "struct { " + strings.Join(fs, "; ") + " }"
	case *types.Interface:
		if t.NumMethods() == 0 {
			return "interface {}"
		}
		var ms []string
		for i := 0; i < t.NumMethods(); i++ {
			m := t.Method(i)
			name := m.Name()
			if !m.Exported() && m.Pkg() != nil {
				// An unexported method by its package's name, as a type.
				name = e.qualifier(m.Pkg()) + "." + name
			}
			ms = append(ms, name+e.reflectSig(m.Type().(*types.Signature)))
		}
		return "interface { " + strings.Join(ms, "; ") + " }"
	}
	return types.TypeString(t, e.qualifier)
}

// reflectSig is a signature as reflect prints it: (int, ...string) (int, error).
func (e *Emitter) reflectSig(sig *types.Signature) string {
	var ps []string
	for i := 0; i < sig.Params().Len(); i++ {
		pt := sig.Params().At(i).Type()
		if sig.Variadic() && i == sig.Params().Len()-1 {
			ps = append(ps, "..."+e.reflectName(pt.(*types.Slice).Elem()))
			continue
		}
		ps = append(ps, e.reflectName(pt))
	}
	s := "(" + strings.Join(ps, ", ") + ")"
	var rs []string
	for i := 0; i < sig.Results().Len(); i++ {
		rs = append(rs, e.reflectName(sig.Results().At(i).Type()))
	}
	switch len(rs) {
	case 0:
	case 1:
		s += " " + rs[0]
	default:
		s += " (" + strings.Join(rs, ", ") + ")"
	}
	return s
}
