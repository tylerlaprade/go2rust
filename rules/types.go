package rules

import (
	"fmt"
	"go/types"
	"strings"
)

// rustType is the Rust type of a Go type (translation_rules.md 1.1).
func (e *Emitter) rustType(t types.Type) string {
	switch t := types.Unalias(t).(type) {
	case *types.Basic:
		return basicType(t)
	case *types.Named:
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
	return b.String()
}

// isCopy reports whether a Go type's Rust type is Copy, so a read needs
// no .clone(): numbers and booleans.
func isCopy(t types.Type) bool {
	b, ok := t.Underlying().(*types.Basic)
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

// isInterface reports a Go interface type.
func isInterface(t types.Type) bool {
	_, ok := t.Underlying().(*types.Interface)
	return ok
}
