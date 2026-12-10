package rules

import (
	"fmt"
	"go/ast"
	"go/types"
	"hash/fnv"
	"strings"
)

// rustType is the Rust type of a Go type (translation_rules.md 1.1).
func (e *Emitter) rustType(t types.Type) string {
	switch t := types.Unalias(t).(type) {
	case *types.Basic:
		return basicType(t)
	case *types.Named:
		if _, ok := core(t).(*types.Interface); ok {
			// Every interface value is an Iface; the interface's own
			// name is the trait its methods are called through.
			return "Iface"
		}
		name := e.objName(t.Obj())
		if args := t.TypeArgs(); args.Len() > 0 {
			var as []string
			for i := 0; i < args.Len(); i++ {
				as = append(as, e.rustType(args.At(i)))
			}
			name += "<" + strings.Join(as, ", ") + ">"
		}
		return name
	case *types.TypeParam:
		return ident(t.Obj().Name())
	case *types.Pointer:
		return "Ptr<" + e.rustType(t.Elem()) + ">"
	case *types.Slice:
		return "Slice<" + e.rustType(t.Elem()) + ">"
	case *types.Array:
		return fmt.Sprintf("[%s; %d]", e.rustType(t.Elem()), t.Len())
	case *types.Map:
		return "Map<" + e.rustType(t.Key()) + ", " + e.rustType(t.Elem()) + ">"
	case *types.Chan:
		return "Chan<" + e.rustType(t.Elem()) + ">"
	case *types.Signature:
		return "Func<" + e.fnTraitType(t) + ">"
	case *types.Interface:
		return "Iface"
	case *types.Struct:
		return e.anonStruct(t)
	case *types.Tuple:
		return e.tupleType(t)
	}
	return fmt.Sprintf("compile_error!(\"go2rust: no Rust type for %T\")", t)
}

// fnTraitType is the closure trait of a function type.
func (e *Emitter) fnTraitType(sig *types.Signature) string {
	var ps []string
	for i := 0; i < sig.Params().Len(); i++ {
		ps = append(ps, e.rustType(sig.Params().At(i).Type()))
	}
	r := e.tupleType(sig.Results())
	if r == "()" {
		return "dyn Fn(" + strings.Join(ps, ", ") + ") + Send + Sync"
	}
	return "dyn Fn(" + strings.Join(ps, ", ") + ") -> " + r + " + Send + Sync"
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

func basicType(t *types.Basic) string {
	switch t.Kind() {
	case types.Bool, types.UntypedBool:
		return "bool"
	case types.Int, types.Int64, types.UntypedInt:
		return "i64"
	case types.Int8:
		return "i8"
	case types.Int16:
		return "i16"
	case types.Int32, types.UntypedRune:
		return "i32"
	case types.Uint, types.Uint64, types.Uintptr:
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

// anonStruct names an unnamed struct type: the runtime has no anonymous
// structs, so each distinct one is declared once in the package, named
// for its fields.
func (e *Emitter) anonStruct(st *types.Struct) string {
	var b strings.Builder
	b.WriteString("Struct")
	for i := 0; i < st.NumFields(); i++ {
		b.WriteString("_" + st.Field(i).Name())
	}
	// Two struct types with the same field names and different field
	// types get different names.
	h := fnv.New32a()
	h.Write([]byte(types.TypeString(st, func(p *types.Package) string { return p.Path() })))
	fmt.Fprintf(&b, "_%06x", h.Sum32()&0xffffff)
	return b.String()
}

// anonStructs are the unnamed struct types a package's code uses, each
// declared once in its crate root.
func (e *Emitter) anonStructs() []*types.Struct {
	seen := map[string]*types.Struct{}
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
			for i := 0; i < t.NumFields(); i++ {
				visit(t.Field(i).Type())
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
				if st, ok := t.Underlying().(*types.Struct); ok {
					for i := 0; i < st.NumFields(); i++ {
						visit(st.Field(i).Type())
					}
				}
			}
		}
	}
	// The package's own declarations and literals; an unnamed struct
	// that comes from another package is that package's.
	for x, tv := range e.facts.Types.Types {
		if _, ok := x.(*ast.CompositeLit); ok {
			visit(tv.Type)
		}
	}
	for _, obj := range e.facts.Types.Defs {
		if obj != nil && obj.Pkg() == e.pkg {
			visit(obj.Type())
		}
	}
	var out []*types.Struct
	for _, k := range sortedKeys(seen) {
		out = append(out, seen[k])
	}
	return out
}

// isCopy reports whether a Go type's Rust type is Copy, so a read needs
// no .clone(): numbers and booleans.
func isCopy(t types.Type) bool {
	b, ok := core(t).(*types.Basic)
	if !ok {
		return false
	}
	_, named := types.Unalias(t).(*types.Named)
	if named {
		// A named type is a newtype struct, which derives Copy only
		// when it is one of these too; reads still clone, harmlessly.
		return false
	}
	switch b.Kind() {
	case types.String, types.UntypedString, types.UnsafePointer, types.UntypedNil, types.Complex64, types.Complex128, types.UntypedComplex:
		return false
	}
	return true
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
				return "0" + basicType(b)
			}
			if b.Info()&types.IsFloat != 0 {
				return "0.0" + basicType(b)
			}
		}
	}
	return "<" + e.rustType(t) + " as Zero>::zero()"
}

// isNamedNonStruct reports a defined type whose underlying type is not a
// struct: a Rust newtype.
func isNamedNonStruct(t types.Type) bool {
	n, ok := types.Unalias(t).(*types.Named)
	if !ok {
		return false
	}
	_, isStruct := n.Underlying().(*types.Struct)
	_, isIface := n.Underlying().(*types.Interface)
	return !isStruct && !isIface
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
	var terms []types.Type
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		switch u := iface.EmbeddedType(i).(type) {
		case *types.Union:
			for j := 0; j < u.Len(); j++ {
				terms = append(terms, u.Term(j).Type())
			}
		case *types.Interface:
		default:
			terms = append(terms, u)
		}
	}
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

func isTypeParam(t types.Type) bool {
	_, ok := types.Unalias(t).(*types.TypeParam)
	return ok
}

// isByteSeq reports a type parameter whose types are strings and byte
// slices, which index, slice and convert alike.
func (e *Emitter) isByteSeq(tp *types.TypeParam) bool {
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	if !ok {
		return false
	}
	n := 0
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		u, ok := iface.EmbeddedType(i).(*types.Union)
		if !ok {
			continue
		}
		for j := 0; j < u.Len(); j++ {
			t := u.Term(j).Type().Underlying()
			if !isString(t) && !isByteSlice(t) {
				return false
			}
			n++
		}
	}
	return n > 0
}
