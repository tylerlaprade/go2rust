package rules

import (
	"fmt"
	"go/types"
	"sort"
	"strings"
)

// ---- Type descriptors (translation_rules.md 4.6).

// goTypeImpls describe a named type and its pointer type to the runtime:
// the name %T prints, and the methods an interface value calls, each a
// wrapper that takes the receiver out of the interface's box.
func (e *Emitter) goTypeImpls(n *types.Named) string {
	var b strings.Builder
	name := ident(n.Obj().Name())
	goTypeName := n.Obj().Name()
	args := typeArgsOf(n)
	tparams := e.typeParams(n.TypeParams())
	self := name + args
	goName := types.TypeString(n, e.qualifier)
	pkgPath := ""
	if n.Obj().Pkg() != nil {
		pkgPath = n.Obj().Pkg().Path()
	}
	var tables [2]string
	var wrappers strings.Builder
	for k, ptr := range []string{"", "*"} {
		var t types.Type = n
		rustSelf := self
		if ptr == "*" {
			t = types.NewPointer(n)
			rustSelf = "Ptr<" + self + ">"
		}
		ms := types.NewMethodSet(t)
		var entries []string
		for i := 0; i < ms.Len(); i++ {
			sel := ms.At(i)
			w, sig := e.methodWrapper(sel, rustSelf, ptr, goTypeName, tparams, args)
			wrappers.WriteString(w)
			wname := wrapperName(goTypeName, ptr, sel.Obj().Name())
			if args != "" {
				wname += "::" + args
			}
			entries = append(entries, fmt.Sprintf("gort::Method::new(%q, %s as %s)", descriptorKey(sel.Obj().(*types.Func)), wname, sig))
		}
		sort.Strings(entries)
		tables[k] = strings.Join(entries, ", ")
	}
	describeFn := "gort::describe"
	if types.Comparable(n) {
		describeFn = "gort::describe_comparable"
	}
	fmt.Fprintf(&b, "impl%s GoType for %s {\n    fn go_type() -> &'static gort::Type {\n        %s::<Self>(%q, %q, %s, %d, || vec![%s], %s)\n    }\n    fn ptr_methods() -> Vec<gort::Method> {\n        vec![%s]\n    }\n}\n",
		tparams, self, describeFn, goName, pkgPath, kindOf(n), e.goSize(n), tables[0], e.typeParts(n), tables[1])
	b.WriteString(wrappers.String())
	return b.String() + "\n"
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
		a := fmt.Sprintf("a%d", i)
		t := e.rustType(sig.Params().At(i).Type())
		ps = append(ps, a+": "+t)
		ts = append(ts, t)
		as = append(as, a)
	}
	res := e.tupleType(sig.Results())
	fnType := fmt.Sprintf("fn(&gort::Val%s) -> %s", prefixComma(ts), res)
	// The receiver, as a Ptr or a value, at the end of the embedded path.
	recv := fmt.Sprintf("r.downcast_ref::<%s>().unwrap().clone()", rustSelf)
	var t types.Type = sel.Recv()
	isPtr := ptr == "*"
	path := sel.Index()[:len(sel.Index())-1]
	for _, i := range path {
		if isPtr {
			t = t.(*types.Pointer).Elem()
			st := core(t).(*types.Struct)
			recv = fmt.Sprintf("%s.with(|v_| v_.%s.clone())", recv, fieldIdent(st, i))
		} else {
			st := core(t).(*types.Struct)
			recv = fmt.Sprintf("%s.%s", recv, fieldIdent(st, i))
		}
		t = core(t).(*types.Struct).Field(i).Type()
		if !isPtr {
			recv = "(" + recv + ").clone()"
		}
		isPtr = isPointer(t)
	}
	_, wantPtr := sig.Recv().Type().(*types.Pointer)
	switch {
	case wantPtr && !isPtr:
		// A pointer method of a value in a box: Go never puts one in T's
		// method set, only in *T's, where the receiver is already a Ptr.
		recv = "Ptr::new(" + recv + ")"
	case !wantPtr && isPtr:
		recv = recv + ".load()"
	}
	body := fmt.Sprintf("%s::%s(%s)", e.methodOwner(m), ident(m.Name()), strings.Join(append([]string{recv}, as...), ", "))
	if owner := sig.Recv().Type(); isInterface(owner) {
		// Promoted from an embedded interface field.
		body = e.ifaceCall(owner, m, recv, as)
	}
	w := fmt.Sprintf("fn %s%s(r: &gort::Val%s) -> %s {\n    %s\n}\n", wrapperName(name, ptr, m.Name()), tparams, prefixComma(ps), res, body)
	return w, fnType
}

// kindOf is a named type's reflect kind.
func kindOf(t types.Type) string {
	switch u := core(t).(type) {
	case *types.Basic:
		switch u.Kind() {
		case types.Bool:
			return "gort::Kind::Bool"
		case types.Int:
			return "gort::Kind::Int"
		case types.Int8:
			return "gort::Kind::Int8"
		case types.Int16:
			return "gort::Kind::Int16"
		case types.Int32:
			return "gort::Kind::Int32"
		case types.Int64:
			return "gort::Kind::Int64"
		case types.Uint:
			return "gort::Kind::Uint"
		case types.Uint8:
			return "gort::Kind::Uint8"
		case types.Uint16:
			return "gort::Kind::Uint16"
		case types.Uint32:
			return "gort::Kind::Uint32"
		case types.Uint64:
			return "gort::Kind::Uint64"
		case types.Uintptr:
			return "gort::Kind::Uintptr"
		case types.Float32:
			return "gort::Kind::Float32"
		case types.Float64:
			return "gort::Kind::Float64"
		case types.Complex64:
			return "gort::Kind::Complex64"
		case types.Complex128:
			return "gort::Kind::Complex128"
		case types.String:
			return "gort::Kind::String"
		case types.UnsafePointer:
			return "gort::Kind::UnsafePointer"
		}
	case *types.Struct:
		return "gort::Kind::Struct"
	case *types.Slice:
		return "gort::Kind::Slice"
	case *types.Array:
		return "gort::Kind::Array"
	case *types.Map:
		return "gort::Kind::Map"
	case *types.Pointer:
		return "gort::Kind::Pointer"
	case *types.Chan:
		return "gort::Kind::Chan"
	case *types.Signature:
		return "gort::Kind::Func"
	case *types.Interface:
		return "gort::Kind::Interface"
	}
	return "gort::Kind::Invalid"
}

// typeParts describes the parts of a type reflect reads: a struct's
// fields, the element of a pointer, slice, array, map or channel, a map's
// key, and what reflect does to a slice, map or channel.
func (e *Emitter) typeParts(t types.Type) string {
	switch u := core(t).(type) {
	case *types.Struct:
		var fs []string
		for i := 0; i < u.NumFields(); i++ {
			f := u.Field(i)
			fs = append(fs, fmt.Sprintf("gort::Field::new::<%s>(%q, std::mem::offset_of!(Self, %s), %v, %v, %q)", e.rustType(f.Type()), f.Name(), fieldIdent(u, i), f.Exported(), f.Embedded(), u.Tag(i)))
		}
		return "gort::Parts::Struct(|| vec![" + strings.Join(fs, ", ") + "])"
	case *types.Pointer:
		return "gort::Parts::Elem(<" + e.rustType(u.Elem()) + " as GoType>::go_type)"
	case *types.Slice:
		return "gort::Parts::slice::<" + e.rustType(u.Elem()) + ">()"
	case *types.Array:
		return fmt.Sprintf("gort::Parts::Array(<%s as GoType>::go_type, %d)", e.rustType(u.Elem()), u.Len())
	case *types.Map:
		return fmt.Sprintf("gort::Parts::map::<%s, %s>()", e.rustType(u.Key()), e.rustType(u.Elem()))
	case *types.Chan:
		return "gort::Parts::chan::<" + e.rustType(u.Elem()) + ">()"
	}
	return "gort::Parts::None"
}

// anonStructDecl declares an unnamed struct type: its fields, zero value,
// equality and descriptor.
func (e *Emitter) anonStructDecl(st *types.Struct) string {
	var b strings.Builder
	name := e.anonStruct(st)
	fmt.Fprintf(&b, "#[derive(Clone)]\n#[repr(C)]\npub struct %s {\n", name)
	var fields, cmp []string
	for i := 0; i < st.NumFields(); i++ {
		f := fieldIdent(st, i)
		fields = append(fields, f)
		if st.Field(i).Name() != "_" {
			cmp = append(cmp, f)
		}
		fmt.Fprintf(&b, "    pub %s: %s,\n", f, e.rustType(st.Field(i).Type()))
	}
	b.WriteString("}\n")
	compare, describeFn := "", "gort::describe"
	if types.Comparable(st) {
		compare = " compare { " + strings.Join(cmp, ", ") + " }"
		describeFn = "gort::describe_comparable"
	}
	fmt.Fprintf(&b, "go_struct!(%s { %s }%s);\n", name, strings.Join(fields, ", "), compare)
	fmt.Fprintf(&b, "impl GoType for %s {\n    fn go_type() -> &'static gort::Type {\n        %s::<Self>(%q, \"\", gort::Kind::Struct, %d, || vec![], %s)\n    }\n}\n",
		name, describeFn, types.TypeString(st, e.qualifier), e.sizeOrZero(st), e.typeParts(st))
	return b.String()
}

// descriptorKey is a method's key in its type's descriptor: methodKey,
// or the name alone when the signature mentions the type's own type
// parameters, which a generic impl cannot spell for each instance; the
// runtime then matches the method by name.
func descriptorKey(m *types.Func) string {
	sig := m.Type().(*types.Signature)
	if sig.RecvTypeParams().Len() > 0 && (hasTypeParam(sig.Params()) || hasTypeParam(sig.Results())) {
		return m.Id()
	}
	return methodKey(m)
}
