package main

import (
	"go/types"
	"strings"
)

// Printing a value held in one of the program's interfaces.
//
// Each trait that declares `__go_as_any` also declares `__go_print`, which
// returns the text fmt prints for the value at the top level of a print: %v
// when plus is false, %+v when it is true. Its default is the value's Display.
// The pointer wrapper (`TPtr`) that boxes a *T overrides it, because Go prints
// a *T held in an interface as T's String() or Error() when it has one, and a
// pointer to a struct as &{...}.
//
// The wrapper's Display is what Go prints for the pointer nested inside a
// slice or map of the interface: the pointee's String() or Error() when *T
// has one, and the pointer's address otherwise.
//
// A map keyed by the interface orders its keys by `__go_key_text`, which
// must not run the program's code: the map can be in the middle of a write
// that String() reads, and two pointers whose String() agree are still two
// keys. Its default is the value's Display; the pointer wrapper's is the
// pointer's address. It is declared only in a package with such a map.

// writeGoPrintTraitMethod writes the default `__go_print` of a trait that
// declares `__go_as_any`, and its `__go_key_text`.
func writeGoPrintTraitMethod(out *strings.Builder) {
	out.WriteString("    fn __go_print(&self, plus: bool) -> String { if plus { format!(\"{:#}\", self) } else { format!(\"{}\", self) } }\n")
	if packageHasLocalInterfaceMapKeys() {
		out.WriteString("    fn __go_key_text(&self) -> String { format!(\"{}\", self) }\n")
	}
}

// packageHasLocalInterfaceMapKeys reports whether the package being written
// keys a map by one of its interfaces.
func packageHasLocalInterfaceMapKeys() bool {
	ctx := GetTranspileContext()
	return ctx != nil && ctx.Package != nil && len(ctx.Package.LocalInterfaceMapKeyTypes) > 0
}

// writePointerWrapperGoKeyTextMethod writes the pointer wrapper's
// `__go_key_text` in its impl of the trait of ifaceName: the pointer's
// address, which two keys share exactly when they are the same pointer. A
// trait of another package has the method only when that package keys a map
// by an interface, so the wrapper keeps the default there.
func writePointerWrapperGoKeyTextMethod(out *strings.Builder, ifaceName string) {
	if !packageHasLocalInterfaceMapKeys() || strings.Contains(rustInterfaceTraitName(ifaceName), "::") {
		return
	}
	if named, _ := localInterfaceNamedTypeByName(ifaceName); named == nil {
		return
	}
	out.WriteString("    fn __go_key_text(&self) -> String {\n")
	out.WriteString("        let __guard = self.0")
	WriteBorrowMethod(out, false)
	out.WriteString(";\n")
	out.WriteString("        match __guard.as_ref() { Some(__v) => format!(\"{:p}\", __v as *const _), None => \"<nil>\".to_string() }\n")
	out.WriteString("    }\n")
}

// writePointerWrapperGoPrintMethod writes the `__go_print` override of the
// pointer wrapper for the local type typeName.
func writePointerWrapperGoPrintMethod(out *strings.Builder, typeName string) {
	pointee, ok := pointerWrapperPointeePrint(typeName)
	if !ok {
		return
	}
	// The pointee prints from a copy taken with the cell's lock released,
	// since its String or Error can read it again through another pointer
	// (#539).
	out.WriteString("    fn __go_print(&self, plus: bool) -> String {\n")
	out.WriteString("        let __pointee = (*self.0")
	WriteBorrowMethod(out, false)
	out.WriteString(").clone();\n")
	out.WriteString("        match __pointee.as_ref() { Some(__v) => ")
	out.WriteString(pointee)
	out.WriteString(", None => \"<nil>\".to_string() }\n")
	out.WriteString("    }\n")
}

// pointerWrapperPointeePrint returns the Rust expression, in terms of the
// pointee __v and the flag plus, that prints a non-nil *T held in an
// interface. It reports false when Go prints the pointer's address, which the
// default `__go_print` already does.
func pointerWrapperPointeePrint(typeName string) (string, bool) {
	// T's Display calls Error() or String() when T or *T has one; Go calls
	// the same method through the pointer.
	if namedTypeStringIsPointerOnly(typeName) {
		// T's Display prints its value; *T prints through String (#467).
		return "__v.__go_pointer_text()", true
	}
	if IsErrorImplType(typeName) || namedTypeHasGoStringMethod(typeName) {
		return "format!(\"{}\", __v)", true
	}
	if !localTypeIsStruct(typeName) {
		return "", false
	}
	return "if plus { format!(\"&{:#}\", __v) } else { format!(\"&{}\", __v) }", true
}

func localTypeIsStruct(typeName string) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.pkg.Scope() == nil {
		return false
	}
	obj, ok := typeInfo.pkg.Scope().Lookup(typeName).(*types.TypeName)
	if !ok || obj.Type() == nil {
		return false
	}
	named, ok := obj.Type().(*types.Named)
	if !ok || named.TypeParams().Len() != 0 {
		return false
	}
	_, ok = named.Underlying().(*types.Struct)
	return ok
}

// goPrintCall returns the Rust String expression that prints recv, a trait
// object of the interface type typ, at the top level of a print. methodRecv
// is written before `.__go_print(..)` when method syntax is unambiguous;
// refRecv, an expression of type &dyn Trait, is passed to the qualified call
// otherwise. It reports false when typ's trait has no `__go_print`.
func goPrintCall(typ types.Type, methodRecv, refRecv string, plus bool) (string, bool) {
	if _, ok := transpiledNamedInterfaceTypeNameFromTypes(typ); !ok {
		return "", false
	}
	flag := "false"
	if plus {
		flag = "true"
	}
	if qualifyingTrait := goAsAnyQualifyingTrait(typ); qualifyingTrait != "" {
		return rustInterfaceTraitName(qualifyingTrait) + "::__go_print(" + refRecv + ", " + flag + ")", true
	}
	return methodRecv + ".__go_print(" + flag + ")", true
}
