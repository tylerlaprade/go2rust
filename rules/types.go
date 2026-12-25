package rules

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"hash/fnv"
	"iter"
	"maps"
	"slices"
	"sort"
	"strings"

	"go2rust/facts"
)

// rustType is the Rust type of a Go type (translation_rules.md 1.1).
func (e *Emitter) rustType(t types.Type) string {
	switch t := types.Unalias(t).(type) {
	case *types.Basic:
		if isUintptr(t) {
			return "gort::Uintptr"
		}
		return basicType(t)
	case *types.Named:
		// A named interface is a newtype of Iface, as every named type is
		// a newtype of its underlying type (4.6).
		name := e.objName(t.Obj())
		if args := t.TypeArgs(); args.Len() > 0 {
			// A generic type declared in a generic function takes the
			// function's type parameters first, which are in scope
			// wherever it is.
			var as []string
			tps := facts.TypeParamsOf(t)
			for _, tp := range tps[:len(tps)-args.Len()] {
				as = append(as, tparamName(tp))
			}
			for i := 0; i < args.Len(); i++ {
				as = append(as, e.rustType(args.At(i)))
			}
			name += "<" + strings.Join(as, ", ") + ">"
		} else if t.TypeParams().Len() == 0 {
			// A type declared in a generic function takes the function's
			// type parameters, which are in scope wherever it is.
			name += typeArgsOf(t)
		}
		return name
	case *types.TypeParam:
		return tparamName(t)
	case *types.Pointer:
		return "Ptr<" + e.rustType(t.Elem()) + ">"
	case *types.Slice:
		return "gort::Slice<" + e.rustType(t.Elem()) + ">"
	case *types.Array:
		return fmt.Sprintf("[%s; %d]", e.rustType(t.Elem()), t.Len())
	case *types.Map:
		return "gort::Map<" + e.rustType(t.Key()) + ", " + e.rustType(t.Elem()) + ">"
	case *types.Chan:
		// A direction makes a type of its own, as in Go.
		switch t.Dir() {
		case types.RecvOnly:
			return "RecvChan<" + e.rustType(t.Elem()) + ">"
		case types.SendOnly:
			return "SendChan<" + e.rustType(t.Elem()) + ">"
		}
		return "Chan<" + e.rustType(t.Elem()) + ">"
	case *types.Signature:
		return "gort::Func<" + e.fnTraitType(t) + ">"
	case *types.Interface:
		if ifaceShaped(t) {
			// Generic over its methods' parameter and result types
			// (anonIface).
			if args := e.ifaceArgs(t); len(args) > 0 {
				return e.shapePath(t) + "<" + strings.Join(args, ", ") + ">"
			}
			return e.shapePath(t)
		}
		return "Iface"
	case *types.Struct:
		if t.NumFields() == 0 {
			// struct{} carries nothing, as () does.
			return "()"
		}
		// Generic over its fields' types but its fixed fields'
		// (anonStruct).
		var args []string
		for i := 0; i < t.NumFields(); i++ {
			if !fixedField(t, i) {
				args = append(args, e.rustType(t.Field(i).Type()))
			}
		}
		if len(args) == 0 {
			return e.shapePath(t)
		}
		return e.shapePath(t) + "<" + strings.Join(args, ", ") + ">"
	case *types.Tuple:
		return e.tupleType(t)
	}
	return fmt.Sprintf("compile_error!(\"go2rust: no Rust type for %T\")", t)
}

// fnTraitType is the closure trait of a function type.
func (e *Emitter) fnTraitType(sig *types.Signature) string {
	var ps []string
	for i := 0; i < sig.Params().Len(); i++ {
		ps = append(ps, e.paramType(sig, i))
	}
	r := e.tupleType(sig.Results())
	if r == "()" {
		return "dyn Fn(" + strings.Join(ps, ", ") + ") + Send + Sync"
	}
	return "dyn Fn(" + strings.Join(ps, ", ") + ") -> " + r + " + Send + Sync"
}

// paramType is the Rust type of a signature's i'th parameter. A
// variadic one's ...T is Variadic<T>, a slice that says it was one: so
// func(...T) and func([]T) are two types, as in Go, and reflect tells
// them apart.
func (e *Emitter) paramType(sig *types.Signature, i int) string {
	t := sig.Params().At(i).Type()
	if s, ok := core(t).(*types.Slice); ok && sig.Variadic() && i == sig.Params().Len()-1 {
		return "Variadic<" + e.rustType(s.Elem()) + ">"
	}
	return e.rustType(t)
}

// tupleType is the Rust type of a function's results: (), one type, or a
// tuple.
func (e *Emitter) tupleType(t *types.Tuple) string {
	if t == nil || t.Len() == 0 {
		return "()"
	}
	if t.Len() == 1 {
		return e.rustType(t.At(0).Type())
	}
	var rs []string
	for i := 0; i < t.Len(); i++ {
		rs = append(rs, e.rustType(t.At(i).Type()))
	}
	return "(" + strings.Join(rs, ", ") + ")"
}

// underType is the type of what under gives for a type whose core type
// is c: a number's own Rust type, which for uintptr its newtype holds.
func (e *Emitter) underType(c types.Type) string {
	if b, ok := c.(*types.Basic); ok && isUintptr(b) {
		return basicType(b)
	}
	return e.rustType(c)
}

// basicType is the Rust type of a predeclared type's values as operands:
// a uintptr's is what its newtype holds.
func basicType(t *types.Basic) string {
	switch t.Kind() {
	case types.Bool, types.UntypedBool:
		return "bool"
	case types.Int, types.UntypedInt:
		// Go's int is the machine's word, as isize is; int64 is i64, a
		// type of its own (translation_rules.md 1.1).
		return "isize"
	case types.Int64:
		return "i64"
	case types.Int8:
		return "i8"
	case types.Int16:
		return "i16"
	case types.Int32, types.UntypedRune:
		return "i32"
	case types.Uint, types.Uintptr:
		return "usize"
	case types.Uint64:
		return "u64"
	case types.Uint8:
		return "u8"
	case types.Uint16:
		return "u16"
	case types.Uint32:
		return "u32"
	case types.Float32:
		return "f32"
	case types.Float64, types.UntypedFloat:
		return "f64"
	case types.Complex64:
		return "C64"
	case types.Complex128, types.UntypedComplex:
		return "C128"
	case types.String, types.UntypedString:
		return "GoString"
	case types.UnsafePointer:
		return "UPtr"
	case types.UntypedNil:
		return "Iface"
	}
	return fmt.Sprintf("compile_error!(\"go2rust: no Rust type for %s\")", t)
}

// anonStruct names an unnamed struct type's Rust struct: the runtime has
// no anonymous structs, so one is declared for each shape, its fields'
// names, tags and embedding, generic over the fields' types. So
// struct{a int} is Struct_a_…<isize>, and struct{a T} in a generic
// function Struct_a_…<T>, which is struct{a int} when T is int, as Go's
// types are; and a field may be of a type declared in a function, which
// only the struct's uses name. A fixed field's type is part of the
// shape instead: the struct has its methods (fixedField).
func (e *Emitter) anonStruct(st *types.Struct) string {
	var b strings.Builder
	b.WriteString("Struct")
	for i := 0; i < st.NumFields(); i++ {
		b.WriteString("_" + st.Field(i).Name())
	}
	// Two shapes with the same field names, differing in tags,
	// embedding or the package of an unexported field, get different
	// names.
	h := fnv.New32a()
	h.Write([]byte(structShape(st)))
	fmt.Fprintf(&b, "_%06x_", h.Sum32()&0xffffff)
	return b.String()
}

// structShape is what identifies an unnamed struct type but its fields'
// types, fixed fields' types included.
func structShape(st *types.Struct) string {
	var fs []string
	for i := 0; i < st.NumFields(); i++ {
		f := st.Field(i)
		pkg := ""
		if !f.Exported() && f.Pkg() != nil {
			pkg = f.Pkg().Path()
		}
		typ := ""
		if fixedField(st, i) {
			// With aliases resolved: two local aliases named C may
			// stand for different types.
			typ = canonical(f.Type())
		}
		fs = append(fs, fmt.Sprintf("%s %s %v %q %s", pkg, f.Name(), f.Embedded(), st.Tag(i), typ))
	}
	return "struct{" + strings.Join(fs, "; ") + "}"
}

// fixedField reports whether field i of an unnamed struct has the type
// it has in every instance of the struct's shape: an embedded field,
// whose methods the struct has, as a method set cannot be generic, of a
// type the crate root can name, not one declared in a function or
// mentioning a type parameter.
func fixedField(st *types.Struct, i int) bool {
	f := st.Field(i)
	if !f.Embedded() {
		return false
	}
	t := types.Unalias(f.Type())
	if p, ok := t.(*types.Pointer); ok {
		t = types.Unalias(p.Elem())
	}
	n, ok := t.(*types.Named)
	if !ok {
		// A predeclared type.
		return true
	}
	if o := n.Obj(); o.Pkg() != nil && o.Parent() != o.Pkg().Scope() {
		return false
	}
	return !hasTypeParam(n)
}

// shapePath names an unnamed struct or interface type where it is used.
// It is declared once, in the lowest package below this one whose
// declarations mention it, so that values passed between packages have
// one Rust type; or in this package.
func (e *Emitter) shapePath(t types.Type) string {
	if home := shapeHome(e.pkg, t, map[*types.Package]bool{}); home != nil && home != e.pkg {
		return e.pkgQualifier(home) + "::" + e.shapeName(t)
	}
	return e.shapeName(t)
}

// shapeName is the Rust name of an unnamed struct or interface type.
func (e *Emitter) shapeName(t types.Type) string {
	if it, ok := t.(*types.Interface); ok {
		return anonIface(it)
	}
	return e.anonStruct(t.(*types.Struct))
}

// shapeHome is the lowest package at or below p whose declarations
// mention t, looking at imports in path order; nil when none does. A
// native package's crate is the runtime's, which declares no shapes.
func shapeHome(p *types.Package, t types.Type, seen map[*types.Package]bool) *types.Package {
	if seen[p] || NativePackage(p.Path()) {
		return nil
	}
	seen[p] = true
	imps := append([]*types.Package(nil), p.Imports()...)
	sort.Slice(imps, func(i, j int) bool { return imps[i].Path() < imps[j].Path() })
	for _, imp := range imps {
		if h := shapeHome(imp, t, seen); h != nil {
			return h
		}
	}
	if mentions(p, t) {
		return p
	}
	return nil
}

// sameShape reports whether a is a declared shape that is b's: an
// unnamed struct of b's shape, or an unnamed interface of b's methods.
func sameShape(a, b types.Type) bool {
	switch a := a.(type) {
	case *types.Struct:
		bs, ok := b.(*types.Struct)
		return ok && a.NumFields() > 0 && structShape(a) == structShape(bs)
	case *types.Interface:
		bi, ok := b.(*types.Interface)
		return ok && ifaceShaped(a) && ifaceShape(a) == ifaceShape(bi)
	}
	return false
}

// anonIface names an unnamed interface type's Rust newtype of NonEmpty,
// one for each shape of method set, so that interface{ M() } is a type
// of its own, as in Go: in %T, reflect, type switches and type
// arguments. Like an unnamed struct's (anonStruct), the newtype is
// generic over the types its methods' parameters and results have
// (ifaceArgs), so that interface{ Get() T } in a generic function is,
// for T = int, the type interface{ Get() int } is elsewhere.
func anonIface(it *types.Interface) string {
	var b strings.Builder
	b.WriteString("Iface")
	for i := 0; i < it.NumMethods(); i++ {
		b.WriteString("_" + it.Method(i).Name())
	}
	h := fnv.New32a()
	h.Write([]byte(ifaceShape(it)))
	fmt.Fprintf(&b, "_%06x_", h.Sum32()&0xffffff)
	return b.String()
}

// ifaceShape identifies an unnamed interface type's newtype: its
// methods' keys without their types (keyID), and how many parameters
// and results each has, and whether it is variadic.
func ifaceShape(it *types.Interface) string {
	var ks []string
	for _, m := range sortedMethods(it) {
		sig := m.Type().(*types.Signature)
		ks = append(ks, fmt.Sprintf("%s %d %d %v", keyID(m), sig.Params().Len(), sig.Results().Len(), sig.Variadic()))
	}
	return "interface{" + strings.Join(ks, "; ") + "}"
}

// ifaceArgs are the type arguments of an unnamed interface's newtype:
// for each method in its method set's order (sortedMethods), its
// parameters' types, a variadic one's element type, then its results'
// types.
func (e *Emitter) ifaceArgs(it *types.Interface) []string {
	var args []string
	for _, m := range sortedMethods(it) {
		sig := m.Type().(*types.Signature)
		for i := 0; i < sig.Params().Len(); i++ {
			t := sig.Params().At(i).Type()
			if sig.Variadic() && i == sig.Params().Len()-1 {
				t = t.(*types.Slice).Elem()
			}
			args = append(args, e.rustType(t))
		}
		for i := 0; i < sig.Results().Len(); i++ {
			args = append(args, e.rustType(sig.Results().At(i).Type()))
		}
	}
	return args
}

// ifaceShaped reports an unnamed interface type that has a newtype of
// its own (anonIface): one with methods. any is Iface.
func ifaceShaped(it *types.Interface) bool {
	return it.NumMethods() > 0 && it.IsMethodSet()
}

func nameableOutsideFunctions(t types.Type) bool {
	switch t := types.Unalias(t).(type) {
	case *types.Named:
		if o := t.Obj(); o.Pkg() != nil && o.Parent() != o.Pkg().Scope() {
			return false
		}
		for i := 0; i < t.TypeArgs().Len(); i++ {
			if !nameableOutsideFunctions(t.TypeArgs().At(i)) {
				return false
			}
		}
	case *types.Pointer:
		return nameableOutsideFunctions(t.Elem())
	case *types.Slice:
		return nameableOutsideFunctions(t.Elem())
	case *types.Array:
		return nameableOutsideFunctions(t.Elem())
	case *types.Chan:
		return nameableOutsideFunctions(t.Elem())
	case *types.Map:
		return nameableOutsideFunctions(t.Key()) && nameableOutsideFunctions(t.Elem())
	case *types.Signature:
		return nameableOutsideFunctions(t.Params()) && nameableOutsideFunctions(t.Results())
	case *types.Tuple:
		for i := 0; i < t.Len(); i++ {
			if !nameableOutsideFunctions(t.At(i).Type()) {
				return false
			}
		}
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if !nameableOutsideFunctions(t.Field(i).Type()) {
				return false
			}
		}
	case *types.Interface:
		for i := 0; i < t.NumMethods(); i++ {
			if !nameableOutsideFunctions(t.Method(i).Type()) {
				return false
			}
		}
	}
	return true
}

// mentions reports whether a package's declarations use the shape t: in
// a declared type, variable, constant or function signature.
func mentions(p *types.Package, shape types.Type) bool {
	seen := map[types.Type]bool{}
	instances := map[string]bool{}
	var in func(t types.Type) bool
	in = func(t types.Type) bool {
		t = types.Unalias(t)
		if seen[t] {
			return false
		}
		seen[t] = true
		switch t := t.(type) {
		case *types.Struct:
			if sameShape(t, shape) {
				return true
			}
			for i := 0; i < t.NumFields(); i++ {
				if in(t.Field(i).Type()) {
					return true
				}
			}
		case *types.Interface:
			if sameShape(t, shape) {
				return true
			}
			for i := 0; i < t.NumMethods(); i++ {
				if in(t.Method(i).Type()) {
					return true
				}
			}
		case *types.Pointer:
			return in(t.Elem())
		case *types.Slice:
			return in(t.Elem())
		case *types.Array:
			return in(t.Elem())
		case *types.Map:
			return in(t.Key()) || in(t.Elem())
		case *types.Chan:
			return in(t.Elem())
		case *types.Signature:
			return in(t.Params()) || in(t.Results())
		case *types.Tuple:
			for i := 0; i < t.Len(); i++ {
				if in(t.At(i).Type()) {
					return true
				}
			}
		case *types.Named:
			if t.Obj().Pkg() != p {
				return false
			}
			if t.TypeArgs().Len() > 0 {
				name := types.TypeString(t, nil)
				if instances[name] {
					return false
				}
				instances[name] = true
			}
			for i := 0; i < t.NumMethods(); i++ {
				if in(t.Method(i).Type()) {
					return true
				}
			}
			switch u := t.Underlying().(type) {
			case *types.Struct:
				// A named struct type is declared as itself, not as an
				// unnamed shape; its fields may mention one.
				for i := 0; i < u.NumFields(); i++ {
					if in(u.Field(i).Type()) {
						return true
					}
				}
				return false
			case *types.Interface:
				// So is a named interface type (usedShapes); its methods
				// may mention one.
				for i := 0; i < u.NumMethods(); i++ {
					if in(u.Method(i).Type()) {
						return true
					}
				}
				return false
			}
			return in(t.Underlying())
		}
		return false
	}
	for _, name := range p.Scope().Names() {
		if in(p.Scope().Lookup(name).Type()) {
			return true
		}
	}
	return false
}

// canonical spells a type with every alias resolved and packages by
// path: one spelling for one type.
func canonical(t types.Type) string {
	t = types.Unalias(t)
	switch t := t.(type) {
	case *types.Named:
		s := t.Obj().Name()
		if t.Obj().Pkg() != nil {
			s = t.Obj().Pkg().Path() + "." + s
		}
		if t.TypeArgs().Len() > 0 {
			var args []string
			for i := 0; i < t.TypeArgs().Len(); i++ {
				args = append(args, canonical(t.TypeArgs().At(i)))
			}
			s += "[" + strings.Join(args, ",") + "]"
		}
		return s
	case *types.Pointer:
		return "*" + canonical(t.Elem())
	case *types.Slice:
		return "[]" + canonical(t.Elem())
	case *types.Array:
		return fmt.Sprintf("[%d]%s", t.Len(), canonical(t.Elem()))
	case *types.Map:
		return "map[" + canonical(t.Key()) + "]" + canonical(t.Elem())
	case *types.Chan:
		return fmt.Sprintf("chan(%d) %s", t.Dir(), canonical(t.Elem()))
	case *types.Struct:
		var fs []string
		for i := 0; i < t.NumFields(); i++ {
			f := t.Field(i)
			fs = append(fs, fmt.Sprintf("%s %v %s %q", f.Name(), f.Embedded(), canonical(f.Type()), t.Tag(i)))
		}
		return "struct{" + strings.Join(fs, "; ") + "}"
	case *types.Signature:
		return "func" + canonical(t.Params()) + canonical(t.Results()) + fmt.Sprint(t.Variadic())
	case *types.Tuple:
		var ts []string
		for i := 0; i < t.Len(); i++ {
			ts = append(ts, canonical(t.At(i).Type()))
		}
		return "(" + strings.Join(ts, ",") + ")"
	}
	return types.TypeString(t, func(p *types.Package) string { return p.Path() })
}

// shapes are the unnamed struct and interface types a package's code
// uses, each declared once in its crate root, unless a package below
// declares it.
func (e *Emitter) shapes() []types.Type {
	var out []types.Type
	for _, t := range e.usedShapes() {
		if home := shapeHome(e.pkg, t, map[*types.Package]bool{}); home == nil || home == e.pkg {
			out = append(out, t)
		}
	}
	return out
}

// usedShapes are the unnamed struct and interface types a package's code
// uses that have Rust types of their own, by their names' order.
func (e *Emitter) usedShapes() []types.Type {
	seen := map[string]types.Type{}
	seenNamed := map[*types.Named]bool{}
	var visit func(t types.Type)
	visit = func(t types.Type) {
		switch t := types.Unalias(t).(type) {
		case *types.Struct:
			name := e.anonStruct(t)
			if _, ok := seen[name]; ok {
				return
			}
			seen[name] = t
			if t.NumFields() == 0 {
				// struct{} is ().
				delete(seen, name)
			}
			for i := 0; i < t.NumFields(); i++ {
				visit(t.Field(i).Type())
			}
		case *types.Interface:
			if ifaceShaped(t) {
				seen[anonIface(t)] = t
			}
			for i := 0; i < t.NumMethods(); i++ {
				visit(t.Method(i).Type())
			}
		case *types.Pointer:
			visit(t.Elem())
		case *types.Slice:
			visit(t.Elem())
		case *types.Array:
			visit(t.Elem())
		case *types.Map:
			visit(t.Key())
			visit(t.Elem())
		case *types.Chan:
			visit(t.Elem())
		case *types.Signature:
			for i := 0; i < t.Params().Len(); i++ {
				visit(t.Params().At(i).Type())
			}
			for i := 0; i < t.Results().Len(); i++ {
				visit(t.Results().At(i).Type())
			}
		case *types.Named:
			// A named type may contain itself through a pointer.
			if seenNamed[t] {
				return
			}
			seenNamed[t] = true
			if t.Obj().Pkg() == e.pkg {
				switch u := t.Underlying().(type) {
				case *types.Struct:
					for i := 0; i < u.NumFields(); i++ {
						visit(u.Field(i).Type())
					}
				case *types.Interface:
					for i := 0; i < u.NumMethods(); i++ {
						visit(u.Method(i).Type())
					}
				}
			}
		}
	}
	// Every expression's type, as a conversion's (*struct{ r int })(nil)
	// names a shape no declaration does, and the package's declarations;
	// a shape a package below declares is that package's (shapes). The
	// struct or interface literal a type declaration spells is the named
	// type's underlying type, not a shape of its own: the named type
	// visits its fields.
	declared := map[types.Type]bool{}
	for _, obj := range e.facts.Types.Defs {
		if tn, ok := obj.(*types.TypeName); ok && !tn.IsAlias() {
			if n, ok := tn.Type().(*types.Named); ok {
				declared[n.Underlying()] = true
			}
		}
	}
	for _, tv := range e.facts.Types.Types {
		// A builtin's operand is no value: the signature go/types
		// records for one call of it is the type of nothing.
		if tv.IsBuiltin() || tv.IsType() && declared[tv.Type] {
			continue
		}
		visit(tv.Type)
	}
	for _, obj := range e.facts.Types.Defs {
		if obj != nil && obj.Pkg() == e.pkg {
			visit(obj.Type())
		}
	}
	var out []types.Type
	for _, k := range sortedKeys(seen) {
		out = append(out, seen[k])
	}
	return out
}

func (e *Emitter) typeLinks() (described, included map[string]map[string]types.Type) {
	described, included = map[string]map[string]types.Type{}, map[string]map[string]types.Type{}
	scopes := e.genericScopes(described, included)
	link := func(linked map[string]map[string]types.Type, t types.Type, entry string, linkedType types.Type) {
		scope := ""
		if tp := typeParamIn(t); tp != nil {
			if scope = scopes[tp]; scope == "" {
				return
			}
		}
		if linked[scope] == nil {
			linked[scope] = map[string]types.Type{}
		}
		linked[scope][entry] = linkedType
	}
	include := func(list string, args []types.Type, listed types.Type) {
		if whole := tupleOf(args); describable(whole) {
			link(included, whole, e.instanceOfList(list, args), listed)
		}
	}
	seenNamed := map[*types.Named]bool{}
	visited := map[types.Type]bool{}
	var visit func(t types.Type)
	visitMethods := func(n int, method func(int) *types.Func) {
		for i := range n {
			m := method(i)
			sig := m.Signature()
			_, ofInterface := sig.Recv().Type().Underlying().(*types.Interface)
			if (m.Exported() || ofInterface) && sig.TypeParams().Len() == 0 {
				visit(types.NewSignatureType(nil, nil, nil, sig.Params(), sig.Results(), sig.Variadic()))
			}
		}
	}
	visit = func(t types.Type) {
		t = types.Unalias(t)
		if visited[t] {
			return
		}
		visited[t] = true
		add := func() {
			if describable(t) {
				link(described, t, e.rustType(t), t)
			}
		}
		switch t := t.(type) {
		case *types.Pointer:
			add()
			visit(t.Elem())
		case *types.Slice:
			add()
			visit(t.Elem())
		case *types.Array:
			add()
			visit(t.Elem())
		case *types.Map:
			add()
			visit(t.Key())
			visit(t.Elem())
		case *types.Chan:
			add()
			visit(t.Elem())
		case *types.Signature:
			if t.TypeParams().Len() > 0 || t.Recv() != nil {
				return
			}
			add()
			for i := 0; i < t.Params().Len(); i++ {
				visit(t.Params().At(i).Type())
			}
			for i := 0; i < t.Results().Len(); i++ {
				visit(t.Results().At(i).Type())
			}
		case *types.Struct:
			if t.NumFields() > 0 {
				add()
			}
			for i := 0; i < t.NumFields(); i++ {
				visit(t.Field(i).Type())
			}
		case *types.Interface:
			if ifaceShaped(t) {
				add()
			}
			visitMethods(t.NumMethods(), t.Method)
		case *types.Named:
			if seenNamed[t] {
				return
			}
			seenNamed[t] = true
			switch {
			case t.TypeArgs().Len() > 0 && !NativePackage(t.Obj().Pkg().Path()):
				if t.Obj().Parent() == t.Obj().Pkg().Scope() {
					include(e.typeListOfType(t.Obj()), slices.Collect(t.TypeArgs().Types()), t)
				}
			case t.Obj().Pkg() == e.pkg || t.TypeArgs().Len() > 0:
				visitMethods(t.NumMethods(), t.Method)
			}
			for a := range t.TypeArgs().Types() {
				visit(a)
			}
			if t.Obj().Pkg() != e.pkg {
				return
			}
			// A struct or interface literal a type declaration spells is
			// the named type's, not a type of its own: its parts are.
			switch u := t.Underlying().(type) {
			case *types.Struct:
				for i := 0; i < u.NumFields(); i++ {
					visit(u.Field(i).Type())
				}
			case *types.Interface:
				visitMethods(u.NumMethods(), u.Method)
			default:
				visit(u)
			}
		}
	}
	declared := map[types.Type]bool{}
	for _, obj := range e.facts.Types.Defs {
		if tn, ok := obj.(*types.TypeName); ok && !tn.IsAlias() {
			if n, ok := tn.Type().(*types.Named); ok {
				declared[n.Underlying()] = true
			}
		}
	}
	called := map[ast.Expr]bool{}
	for x := range e.facts.Types.Types {
		if call, ok := x.(*ast.CallExpr); ok {
			callee := ast.Unparen(call.Fun)
			generic := callee
			switch index := callee.(type) {
			case *ast.IndexExpr:
				generic = ast.Unparen(index.X)
			case *ast.IndexListExpr:
				generic = ast.Unparen(index.X)
			}
			if e.namesFunction(generic) {
				called[callee], called[generic] = true, true
			}
		}
	}
	for x, tv := range e.facts.Types.Types {
		// A builtin's operand is no value: the signature go/types
		// records for one call of it is the type of nothing.
		if tv.IsBuiltin() || tv.IsType() && declared[tv.Type] {
			continue
		}
		if called[ast.Unparen(x)] {
			continue
		}
		visit(tv.Type)
	}
	for _, obj := range e.facts.Types.Defs {
		if _, isFunc := obj.(*types.Func); isFunc {
			continue
		}
		if obj != nil && obj.Pkg() == e.pkg {
			visit(obj.Type())
		}
	}
	for id, inst := range e.facts.Types.Instances {
		if fn, ok := e.facts.Types.Uses[id].(*types.Func); ok && !NativePackage(fn.Pkg().Path()) {
			var owner []types.Type
			if recv := fn.Signature().Recv(); recv != nil {
				owner = slices.Collect(receiverType(recv).TypeArgs().Types())
			}
			include(e.typeListOfFunc(fn.Origin()), append(owner, slices.Collect(inst.TypeArgs.Types())...), nil)
		}
	}
	e.dropRepeated(described, included)
	return described, included
}

func (e *Emitter) dropRepeated(described, included map[string]map[string]types.Type) {
	owners := map[string]*types.Named{}
	ownList := map[string]string{}
	for _, obj := range e.facts.Types.Defs {
		switch obj := obj.(type) {
		case *types.Func:
			recv := obj.Signature().Recv()
			if recv == nil || obj.Name() == "_" || obj.Signature().TypeParams().Len() > 0 {
				continue
			}
			if tps := typeParamList(obj.Signature().RecvTypeParams()); len(tps) > 0 {
				owners[e.typeListOfFunc(obj)+e.typeParams(tps)] = receiverType(recv)
			}
		case *types.TypeName:
			if n, ok := obj.Type().(*types.Named); ok && !obj.IsAlias() && n.TypeParams().Len() > 0 {
				ownList[e.typeListOfType(obj)+e.typeParams(typeParamList(n.TypeParams()))] = e.typeListOfType(obj) + turbofish(n.TypeParams())
			}
		}
	}
	for scope, lists := range included {
		if own, ofType := ownList[scope]; ofType {
			delete(lists, own)
			e.dropParts(described[scope], nil)
			continue
		}
		if owner := owners[scope]; owner != nil {
			own := e.instanceOfList(e.typeListOfType(owner.Obj()), slices.Collect(owner.TypeArgs().Types()))
			types, others := e.listedWith(owner)
			delete(lists, own)
			for list := range others {
				delete(lists, list)
			}
			for t := range types {
				delete(described[scope], t)
			}
		}
		for _, list := range sortedKeys(lists) {
			if t, ok := lists[list].(*types.Named); ok {
				_, others := e.listedWith(t)
				for other := range others {
					if other != list {
						delete(lists, other)
					}
				}
			}
		}
		listed := map[string]bool{}
		for _, t := range lists {
			if n, ok := t.(*types.Named); ok {
				types, _ := e.listedWith(n)
				maps.Copy(listed, types)
			}
		}
		e.dropParts(described[scope], listed)
	}
	for scope, types := range described {
		if included[scope] == nil {
			e.dropParts(types, nil)
		}
	}
	for scope := range owners {
		if len(described[scope])+len(included[scope]) > 0 {
			continue
		}
		delete(described, scope)
		delete(included, scope)
		list := scope[:strings.IndexByte(scope, '<')]
		for _, lists := range included {
			for name := range lists {
				if strings.HasPrefix(name, list+"::<") {
					delete(lists, name)
				}
			}
		}
	}
}

func (e *Emitter) dropParts(described map[string]types.Type, listed map[string]bool) {
	for _, name := range sortedKeys(described) {
		if listed[name] {
			delete(described, name)
		}
	}
	for _, name := range sortedKeys(described) {
		t, kept := described[name]
		if !kept {
			continue
		}
		for part := range e.partsOf(t) {
			if part != name {
				delete(described, part)
			}
		}
	}
}

func (e *Emitter) partsOf(whole types.Type) map[string]bool {
	parts := map[string]bool{}
	seen := map[types.Type]bool{}
	var walk func(t types.Type)
	walk = func(t types.Type) {
		for part := range describedWith(t) {
			if part = types.Unalias(part); !seen[part] {
				seen[part] = true
				if describable(part) {
					parts[e.rustType(part)] = true
				}
				walk(part)
			}
		}
	}
	walk(whole)
	return parts
}

func describedWith(t types.Type) iter.Seq[types.Type] {
	return func(yield func(types.Type) bool) {
		if n, ok := types.Unalias(t).(*types.Named); ok && n.Obj().Pkg() != nil && NativePackage(n.Obj().Pkg().Path()) {
			return
		}
		if isTypeParam(t) {
			return
		}
		switch u := t.Underlying().(type) {
		case *types.Pointer:
			yield(u.Elem())
		case *types.Slice:
			yield(u.Elem())
		case *types.Array:
			yield(u.Elem())
		case *types.Chan:
			yield(u.Elem())
		case *types.Map:
			_ = yield(u.Key()) && yield(u.Elem())
		case *types.Signature:
			for _, vars := range []*types.Tuple{u.Params(), u.Results()} {
				for v := range vars.Variables() {
					if !yield(v.Type()) {
						return
					}
				}
			}
		case *types.Struct:
			for f := range u.Fields() {
				if !yield(f.Type()) {
					return
				}
			}
		case *types.Interface, *types.Basic, *types.Tuple:
		default:
			panic(fmt.Sprintf("the parts of %T", u))
		}
	}
}

func (e *Emitter) listedWith(owner *types.Named) (described, included map[string]bool) {
	described, included = map[string]bool{}, map[string]bool{}
	seen := map[types.Type]bool{}
	var walk func(t types.Type, home *types.Package)
	walkType := func(n *types.Named) {
		if byPointer(n) {
			walk(types.NewPointer(n), n.Obj().Pkg())
		}
		for part := range describedWith(n) {
			walk(part, n.Obj().Pkg())
		}
	}
	walk = func(t types.Type, home *types.Package) {
		t = types.Unalias(t)
		if seen[t] {
			return
		}
		seen[t] = true
		if n, ok := t.(*types.Named); ok {
			args := slices.Collect(n.TypeArgs().Types())
			switch {
			case n.Obj().Pkg() == nil || NativePackage(n.Obj().Pkg().Path()) || n.Obj().Parent() != n.Obj().Pkg().Scope():
			case len(args) > 0:
				if list := e.instanceOfList(e.typeListOfType(n.Obj()), args); describable(tupleOf(args)) && !included[list] {
					included[list] = true
					walkType(n)
				}
			case n.Obj().Pkg() == home:
				for part := range describedWith(n) {
					walk(part, home)
				}
			}
			return
		}
		if describable(t) {
			described[e.rustType(t)] = true
			maps.Copy(described, e.partsOf(t))
		}
		for part := range describedWith(t) {
			walk(part, home)
		}
	}
	walkType(owner)
	return described, included
}

func byPointer(n *types.Named) bool {
	for m := range n.Origin().Methods() {
		if _, ok := types.Unalias(m.Signature().Recv().Type()).(*types.Pointer); ok && m.Signature().TypeParams().Len() == 0 && m.Name() != "_" {
			return true
		}
	}
	return false
}

func describable(t types.Type) bool {
	return nameableOutsideFunctions(t) && !mentionsNative(t, map[types.Type]bool{})
}

func tupleOf(ts []types.Type) *types.Tuple {
	var vars []*types.Var
	for _, t := range ts {
		vars = append(vars, types.NewVar(token.NoPos, nil, "", t))
	}
	return types.NewTuple(vars...)
}

func (e *Emitter) instanceOfList(list string, args []types.Type) string {
	var names []string
	for _, a := range args {
		names = append(names, e.rustType(a))
	}
	return fmt.Sprintf("%s::<%s>", list, strings.Join(names, ", "))
}

func (e *Emitter) genericScopes(described, included map[string]map[string]types.Type) map[*types.TypeParam]string {
	scopes := map[*types.TypeParam]string{}
	enter := func(list string, tps []*types.TypeParam) string {
		scope := list + e.typeParams(tps)
		described[scope], included[scope] = map[string]types.Type{}, map[string]types.Type{}
		for _, tp := range tps {
			scopes[tp] = scope
		}
		return scope
	}
	for _, obj := range e.facts.Types.Defs {
		switch obj := obj.(type) {
		case *types.Func:
			sig := obj.Signature()
			if tps := append(typeParamList(sig.RecvTypeParams()), typeParamList(sig.TypeParams())...); len(tps) > 0 && obj.Name() != "_" {
				enter(e.typeListOfFunc(obj), tps)
			}
		case *types.TypeName:
			n, ok := obj.Type().(*types.Named)
			if !ok || obj.IsAlias() || n.TypeParams().Len() == 0 || obj.Parent() != e.pkg.Scope() || obj.Name() == "_" {
				continue
			}
			tps := typeParamList(n.TypeParams())
			scope := enter(e.typeListOfType(obj), tps)
			if byPointer(n) {
				var args []types.Type
				for _, tp := range tps {
					args = append(args, tp)
				}
				instance, err := types.Instantiate(nil, n, args, false)
				if err != nil {
					panic(err)
				}
				if pointer := types.NewPointer(instance); describable(pointer) {
					described[scope][e.rustType(pointer)] = pointer
				}
			}
			for m := range n.Methods() {
				if m.Signature().TypeParams().Len() == 0 && m.Name() != "_" {
					included[scope][e.typeListOfFunc(m)+turbofish(n.TypeParams())] = nil
				}
			}
		}
	}
	return scopes
}

func (e *Emitter) typeListOfType(t *types.TypeName) string {
	return e.typeList(t, "of", strings.TrimPrefix(ident(t.Name()), "r#"))
}

func (e *Emitter) typeListOfFunc(f *types.Func) string {
	name := strings.TrimPrefix(ident(f.Name()), "r#")
	if recv := f.Signature().Recv(); recv != nil {
		owner := receiverType(recv).Obj()
		return e.typeList(owner, "in", fmt.Sprintf("%d_%s_%s", len(owner.Name()), owner.Name(), name))
	}
	return e.typeList(f, "in", name)
}

func (e *Emitter) typeList(declared types.Object, relation, name string) string {
	list := "__types" + ModuleSuffix + "::" + relation + "_" + name
	if declared.Pkg() != e.pkg {
		return e.pkgQualifier(declared.Pkg()) + "::" + list
	}
	return "crate::" + list
}

func receiverType(recv *types.Var) *types.Named {
	t := recv.Type()
	if p, ok := types.Unalias(t).(*types.Pointer); ok {
		t = p.Elem()
	}
	return types.Unalias(t).(*types.Named)
}

func (e *Emitter) TypeLists() string {
	described, included := e.typeLinks()
	lists := e.tmpName("lists")
	var b strings.Builder
	for _, scope := range sortedKeys(included) {
		if scope == "" {
			continue
		}
		parameter := lists
		if len(described[scope])+len(included[scope]) == 0 {
			parameter = "_"
		}
		fmt.Fprintf(&b, "pub fn %s(%s: &mut gort::abi::TypeLists) {\n", scope[strings.LastIndex(scope[:strings.IndexByte(scope, '<')], "::")+2:], parameter)
		for _, t := range sortedKeys(described[scope]) {
			fmt.Fprintf(&b, "    %s.describe::<%s>();\n", lists, t)
		}
		for _, list := range sortedKeys(included[scope]) {
			fmt.Fprintf(&b, "    %s.include(%s);\n", lists, list)
		}
		b.WriteString("}\n\n")
	}
	return b.String()
}

func typeParamIn(t types.Type) *types.TypeParam {
	switch t := types.Unalias(t).(type) {
	case *types.TypeParam:
		return t
	case *types.Named:
		for a := range t.TypeArgs().Types() {
			if tp := typeParamIn(a); tp != nil {
				return tp
			}
		}
	case *types.Pointer:
		return typeParamIn(t.Elem())
	case *types.Slice:
		return typeParamIn(t.Elem())
	case *types.Array:
		return typeParamIn(t.Elem())
	case *types.Chan:
		return typeParamIn(t.Elem())
	case *types.Map:
		if tp := typeParamIn(t.Key()); tp != nil {
			return tp
		}
		return typeParamIn(t.Elem())
	case *types.Signature:
		if tp := typeParamIn(t.Params()); tp != nil {
			return tp
		}
		return typeParamIn(t.Results())
	case *types.Tuple:
		for v := range t.Variables() {
			if tp := typeParamIn(v.Type()); tp != nil {
				return tp
			}
		}
	case *types.Struct:
		for f := range t.Fields() {
			if tp := typeParamIn(f.Type()); tp != nil {
				return tp
			}
		}
	case *types.Interface:
		for m := range t.Methods() {
			if tp := typeParamIn(m.Type()); tp != nil {
				return tp
			}
		}
	}
	return nil
}

func (e *Emitter) namesFunction(x ast.Expr) bool {
	id, _ := x.(*ast.Ident)
	if sel, ok := x.(*ast.SelectorExpr); ok {
		id = sel.Sel
	}
	if id == nil {
		return false
	}
	_, ok := e.facts.Types.Uses[id].(*types.Func)
	return ok
}

// mentionsNative reports a type that mentions a named type of a package
// the runtime implements by hand, which need not have a descriptor.
func mentionsNative(t types.Type, seen map[types.Type]bool) bool {
	if seen[t] {
		return false
	}
	seen[t] = true
	switch t := types.Unalias(t).(type) {
	case *types.Named:
		return t.Obj().Pkg() != nil && NativePackage(t.Obj().Pkg().Path())
	case *types.Pointer:
		return mentionsNative(t.Elem(), seen)
	case *types.Slice:
		return mentionsNative(t.Elem(), seen)
	case *types.Array:
		return mentionsNative(t.Elem(), seen)
	case *types.Chan:
		return mentionsNative(t.Elem(), seen)
	case *types.Map:
		return mentionsNative(t.Key(), seen) || mentionsNative(t.Elem(), seen)
	case *types.Signature:
		for i := 0; i < t.Params().Len(); i++ {
			if mentionsNative(t.Params().At(i).Type(), seen) {
				return true
			}
		}
		for i := 0; i < t.Results().Len(); i++ {
			if mentionsNative(t.Results().At(i).Type(), seen) {
				return true
			}
		}
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if mentionsNative(t.Field(i).Type(), seen) {
				return true
			}
		}
	}
	return false
}

// zeroValue is the zero value of a Go type.
func (e *Emitter) zeroValue(t types.Type) string {
	if _, named := types.Unalias(t).(*types.Named); !named {
		if b, ok := t.(*types.Basic); ok {
			switch b.Kind() {
			case types.Bool, types.UntypedBool:
				return "false"
			case types.String, types.UntypedString:
				return "GoString::new()"
			}
			if b.Info()&types.IsInteger != 0 {
				return e.wrap("0"+basicType(b), t)
			}
			if b.Info()&types.IsFloat != 0 {
				return "0.0" + basicType(b)
			}
		}
	}
	return "<" + e.rustType(t) + " as Zero>::zero()"
}

// isNewtype reports a type that is a Rust newtype of its underlying
// type: a defined type that is not a struct, a type defined from one of
// the runtime's structs, or uintptr, which Rust would not tell from uint.
func isNewtype(t types.Type) bool {
	if isUintptr(t) {
		return true
	}
	n, ok := types.Unalias(t).(*types.Named)
	if !ok {
		return false
	}
	_, isStruct := n.Underlying().(*types.Struct)
	_, isIface := n.Underlying().(*types.Interface)
	return !isStruct && !isIface || runtimeStruct(n) != nil
}

// runtimeStruct is the runtime's struct type that t is defined from, as
// sync.Mutex for type T sync.Mutex, or nil. The runtime's structs need
// not have the fields of Go's, so such a type holds the runtime's (4.8).
// Its fields are of the runtime's package, which no struct type written
// in another package has.
func runtimeStruct(t types.Type) *types.Named {
	n, ok := types.Unalias(t).(*types.Named)
	if !ok || n.Obj().Pkg() == nil || NativePackage(n.Obj().Pkg().Path()) {
		return nil
	}
	st, ok := n.Underlying().(*types.Struct)
	if !ok || st.NumFields() == 0 || !NativePackage(st.Field(0).Pkg().Path()) {
		return nil
	}
	scope := st.Field(0).Pkg().Scope()
	for _, name := range scope.Names() {
		tn, ok := scope.Lookup(name).(*types.TypeName)
		if !ok || tn.IsAlias() {
			continue
		}
		base := tn.Type().(*types.Named)
		bst, ok := base.Underlying().(*types.Struct)
		if !ok || bst.NumFields() == 0 || bst.Field(0) != st.Field(0).Origin() {
			continue
		}
		if base.TypeParams().Len() == 0 {
			return base
		}
		args := make([]types.Type, base.TypeParams().Len())
		for i := range bst.NumFields() {
			bindTypeArgs(bst.Field(i).Type(), st.Field(i).Type(), args)
		}
		if inst, err := types.Instantiate(nil, base, args, false); err == nil {
			return inst.(*types.Named)
		}
	}
	return nil
}

// bindTypeArgs finds the type arguments that make a generic struct's
// field type, a pointer to a type parameter or an array of those, t.
func bindTypeArgs(generic, t types.Type, args []types.Type) {
	switch g := generic.(type) {
	case *types.TypeParam:
		args[g.Index()] = t
	case *types.Pointer:
		if p, ok := t.(*types.Pointer); ok {
			bindTypeArgs(g.Elem(), p.Elem(), args)
		}
	case *types.Array:
		if a, ok := t.(*types.Array); ok {
			bindTypeArgs(g.Elem(), a.Elem(), args)
		}
	}
}

func isUintptr(t types.Type) bool {
	return types.Identical(t, types.Typ[types.Uintptr])
}

// comparableShape reports a type Go can compare once its type
// parameters are comparable types: == of a generic struct exists for the
// instances whose type arguments compare.
func comparableShape(t types.Type) bool {
	seen := map[types.Type]bool{}
	var ok func(t types.Type) bool
	ok = func(t types.Type) bool {
		t = types.Unalias(t)
		if seen[t] {
			return true
		}
		seen[t] = true
		switch u := t.(type) {
		case *types.TypeParam:
			return true
		case *types.Named:
			if u.TypeArgs().Len() > 0 && !types.Comparable(u) {
				return ok(u.Underlying())
			}
			return types.Comparable(u) || ok(u.Underlying())
		case *types.Struct:
			for i := 0; i < u.NumFields(); i++ {
				if !ok(u.Field(i).Type()) {
					return false
				}
			}
			return true
		case *types.Array:
			return ok(u.Elem())
		}
		return types.Comparable(t)
	}
	return ok(t)
}

// isInterface reports a Go interface type. A type parameter is not one:
// its values are values of its type argument.
func isInterface(t types.Type) bool {
	if isTypeParam(t) {
		return false
	}
	_, ok := t.Underlying().(*types.Interface)
	return ok
}

// hasTypeParam reports a type that mentions a type parameter.
func hasTypeParam(t types.Type) bool {
	switch t := types.Unalias(t).(type) {
	case *types.TypeParam:
		return true
	case *types.Pointer:
		return hasTypeParam(t.Elem())
	case *types.Slice:
		return hasTypeParam(t.Elem())
	case *types.Array:
		return hasTypeParam(t.Elem())
	case *types.Map:
		return hasTypeParam(t.Key()) || hasTypeParam(t.Elem())
	case *types.Chan:
		return hasTypeParam(t.Elem())
	case *types.Named:
		for i := 0; i < t.TypeArgs().Len(); i++ {
			if hasTypeParam(t.TypeArgs().At(i)) {
				return true
			}
		}
		if len(facts.TypeParamsOf(t)) > t.TypeParams().Len() {
			// Declared in a generic function.
			return true
		}
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if hasTypeParam(t.Field(i).Type()) {
				return true
			}
		}
	case *types.Tuple:
		for i := 0; i < t.Len(); i++ {
			if hasTypeParam(t.At(i).Type()) {
				return true
			}
		}
	case *types.Signature:
		return hasTypeParam(t.Params()) || hasTypeParam(t.Results())
	case *types.Interface:
		for i := 0; i < t.NumMethods(); i++ {
			if hasTypeParam(t.Method(i).Type()) {
				return true
			}
		}
	}
	return false
}

// core is the type that a value's operations work on: a type's
// underlying type, or a type parameter's core type, the one underlying
// type all its constraint's types share. A type parameter without one
// (a union of numbers, say) is its own core: its operations go through
// its bounds.
func core(t types.Type) types.Type {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok {
		return t.Underlying()
	}
	if c := coreType(tp); c != nil {
		return c.Underlying()
	}
	return tp
}

// coreType is a type parameter's core type, or nil.
func coreType(tp *types.TypeParam) types.Type {
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	if !ok {
		return nil
	}
	terms := typeTerms(iface)
	if len(terms) == 0 {
		return nil
	}
	c := terms[0].Underlying()
	for _, t := range terms[1:] {
		if !types.Identical(t.Underlying(), c) {
			return nil
		}
	}
	return c
}

// typeTerms are the types a constraint allows; none when it lists none,
// as an interface of methods only.
func typeTerms(iface *types.Interface) []types.Type {
	terms, _ := typeSet(iface)
	var ts []types.Type
	for _, t := range terms {
		ts = append(ts, t.Type())
	}
	return ts
}

// typeSet is an interface's type set but for its methods: the types in
// everything it embeds, or limited false for every type.
func typeSet(iface *types.Interface) (terms []*types.Term, limited bool) {
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		of, ok := embeddedSet(iface.EmbeddedType(i))
		if !ok {
			continue
		}
		if limited {
			of = intersect(terms, of)
		}
		terms, limited = of, true
	}
	return terms, limited
}

// embeddedSet is the type set of an interface's embedded element: a
// union's is each of its terms', which may be constraints themselves.
func embeddedSet(t types.Type) (terms []*types.Term, limited bool) {
	u, ok := types.Unalias(t).(*types.Union)
	if !ok {
		if iface, ok := t.Underlying().(*types.Interface); ok {
			return typeSet(iface)
		}
		return []*types.Term{types.NewTerm(false, t)}, true
	}
	for j := 0; j < u.Len(); j++ {
		iface, ok := u.Term(j).Type().Underlying().(*types.Interface)
		if !ok {
			terms = append(terms, u.Term(j))
			continue
		}
		of, ok := typeSet(iface)
		if !ok {
			return nil, false
		}
		terms = append(terms, of...)
	}
	return terms, true
}

// intersect is the types in both of two unions.
func intersect(as, bs []*types.Term) []*types.Term {
	var both []*types.Term
	for _, a := range as {
		for _, b := range bs {
			switch {
			case types.Identical(a.Type(), b.Type()):
				both = append(both, types.NewTerm(a.Tilde() && b.Tilde(), a.Type()))
			case a.Tilde() && types.Identical(a.Type(), b.Type().Underlying()):
				both = append(both, b)
			case b.Tilde() && types.Identical(b.Type(), a.Type().Underlying()):
				both = append(both, a)
			}
		}
	}
	return both
}

func isTypeParam(t types.Type) bool {
	_, ok := types.Unalias(t).(*types.TypeParam)
	return ok
}

// isByteSeq reports a type parameter whose types are strings and byte
// slices, which index, slice and convert alike.
// seqElem is the element type of a type parameter whose type set is
// slices, arrays and pointers to arrays of one element type, and has no
// core type: a union that indexes through GoSeq. nil otherwise.
func seqElem(tp *types.TypeParam) types.Type {
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	if !ok || coreType(tp) != nil {
		return nil
	}
	var elem types.Type
	terms := typeTerms(iface)
	for _, t := range terms {
		var el types.Type
		switch u := t.Underlying().(type) {
		case *types.Slice:
			el = u.Elem()
		case *types.Array:
			el = u.Elem()
		case *types.Pointer:
			a, ok := u.Elem().Underlying().(*types.Array)
			if !ok {
				return nil
			}
			el = a.Elem()
		default:
			return nil
		}
		if elem != nil && !types.Identical(elem, el) {
			return nil
		}
		elem = el
	}
	return elem
}

func (e *Emitter) isByteSeq(tp *types.TypeParam) bool {
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	if !ok {
		return false
	}
	terms := typeTerms(iface)
	for _, t := range terms {
		if u := t.Underlying(); !isString(u) && !isByteSlice(u) {
			return false
		}
	}
	return len(terms) > 0
}
