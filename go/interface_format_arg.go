package main

import (
	"go/ast"
	"go/types"
	"strings"
)

// A value of one of the package's interfaces is a cell of a Box<dyn Trait>.
// Boxing that cell for go_sprintf gave format_any a type it has no case for,
// so fmt.Printf("%v %T", shape, shape) panicked. fmt sees the interface's
// dynamic value: the trait object is cloned and upcast to Any, which holds
// the Rect or the Circle itself, and format_any gets a case for each type
// of the package that implements the interface.

// writeLocalInterfaceDynamicValueBox writes a Box<dyn Any> of the dynamic
// value of arg, a non-nil value of one of the package's interfaces, and
// reports whether arg is one.
func writeLocalInterfaceDynamicValueBox(out *strings.Builder, arg ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	argType := typeInfo.GetType(arg)
	named, ok := types.Unalias(argType).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() != typeInfo.pkg {
		return false
	}
	iface, ok := named.Underlying().(*types.Interface)
	if !ok || iface.NumMethods() == 0 {
		return false
	}
	ifaceName, ok := transpiledNamedInterfaceTypeNameFromTypes(argType)
	if !ok {
		return false
	}
	switch unwrapParens(arg).(type) {
	case *ast.Ident, *ast.SelectorExpr:
	default:
		return false
	}
	if ident, ok := unwrapParens(arg).(*ast.Ident); ok {
		// The variable must be the interface's cell: a range variable over
		// a slice of interface values is a reference to one.
		if varType, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar {
			if !isWrappedRangeVarType(varType) {
				return false
			}
		} else if isVarBare(ident.Name) {
			return false
		}
	}
	registerLocalInterfaceImplementerFormatCases(iface)
	anyBox := rustAnyTraitObject()
	out.WriteString("{ let __iface_holder = ")
	TranspileExpressionContext(out, arg, LValue)
	out.WriteString(".clone(); let __iface_guard = __iface_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; let __iface: ")
	out.WriteString(rustLocalInterfaceTraitObject(ifaceName))
	out.WriteString(" = __iface_guard.as_ref().unwrap().__go_clone_box_")
	out.WriteString(traitMethodSuffix(ifaceName))
	out.WriteString("(); __iface as ")
	out.WriteString(anyBox)
	out.WriteString(" }")
	return true
}

// registerLocalInterfaceImplementerFormatCases gives format_any and %T a
// case for each type of the package that implements iface. A *T is held in
// the interface as T's Ptr wrapper, whether T's methods have pointer
// receivers or value ones.
func registerLocalInterfaceImplementerFormatCases(iface *types.Interface) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.pkg.Scope() == nil {
		return
	}
	scope := typeInfo.pkg.Scope()
	for _, name := range scope.Names() {
		obj, ok := scope.Lookup(name).(*types.TypeName)
		if !ok || obj.IsAlias() {
			continue
		}
		named, ok := obj.Type().(*types.Named)
		if !ok || named.TypeParams().Len() > 0 {
			continue
		}
		if _, isInterface := named.Underlying().(*types.Interface); isInterface {
			continue
		}
		if sourceMappedDeclIsPruned(obj) {
			// Dead code elimination left the type out of the crate.
			continue
		}
		if types.Implements(named, iface) {
			RegisterAnyCloneType(named)
			if _, isFunc := named.Underlying().(*types.Signature); isFunc {
				// A defined func type gets no pointer wrapper.
				continue
			}
		}
		// A *T is in the interface as T's pointer wrapper, whether its
		// methods have value receivers or pointer ones.
		pointer := types.NewPointer(named)
		if !types.Implements(pointer, iface) {
			continue
		}
		goName, ok := goDynamicTypeName(pointer)
		if !ok {
			continue
		}
		wrapper := pointerLocalInterfaceWrapperNameForUse(name, "")
		registerAnyFormatArm(wrapper, localInterfacePointerFormatArm(pointer))
		registerGoTypeNameForRustType(wrapper, goName)
	}
}

// registerAnyFormatArm adds a format_any case for a Rust type.
func registerAnyFormatArm(rustType string, arm anyFormatArm) {
	NeedFormatAny()
	if helpers := activeHelperTracker(); helpers != nil {
		if helpers.anyFormatArms == nil {
			helpers.anyFormatArms = make(map[string]anyFormatArm)
		}
		helpers.anyFormatArms[rustType] = arm
	}
}

// localInterfacePointerFormatArm is the format_any case of a pointer held in
// one of the program's interfaces. A pointer whose type has a String or
// Error method prints through it, so the case formats the pointee, whose
// Display calls the method; a nil pointer prints as <nil>. A pointer to a
// struct prints as the handle's case does, & and the struct when it is the
// value printed and its address inside another; the wrapper holds the
// handle. Any other pointer prints through the wrapper's Display, as the
// pointer does.
func localInterfacePointerFormatArm(pointer types.Type) anyFormatArm {
	if !typeHasGoStringMethod(pointer) && !isConcreteGoErrorValue(pointer) {
		if arm, ok := anyFormatArmForType(pointer); ok && arm.needsFormatPointer {
			arm.expr = "{ let v = &v.0; " + arm.expr + " }"
			if arm.fieldsExpr != "" {
				arm.fieldsExpr = "{ let v = &v.0; " + arm.fieldsExpr + " }"
			}
			return arm
		}
		return anyFormatArm{expr: `format!("{}", v)`}
	}
	var expr strings.Builder
	elem := pointer
	if ptr, ok := types.Unalias(pointer).(*types.Pointer); ok {
		elem = ptr.Elem()
	}
	writeCopiedPointeeMatch(&expr, "v.0", pointeeTextExpr(elem, "__pointee"))
	return anyFormatArm{expr: expr.String(), text: true}
}
