package main

import (
	"go/types"
	"strconv"
	"strings"
)

// anyFormatArmForType says how format_any prints a boxed value of type typ,
// or reports false to leave the type to format_any's fallback. It answers
// only for shapes the typed print path prints with one known helper, and only
// for element types that are certain to implement Display, because a case
// that does not compile breaks a program that otherwise builds.
func anyFormatArmForType(typ types.Type) (anyFormatArm, bool) {
	if typ == nil || typeMentionsTypeParam(typ) {
		return anyFormatArm{}, false
	}
	switch t := types.Unalias(typ).(type) {
	case *types.Named:
		if _, isStruct := t.Underlying().(*types.Struct); isStruct {
			if anonymous, local := functionLocalStructRustType(t); local && anonymous != "" {
				// A struct type declared in a function prints as the
				// anonymous struct it is written as (#413).
				return anyFormatArm{expr: `format!("{}", v)`, fields: true}, true
			}
		}
		if anyFormatTypeIsLocalStruct(t) {
			text := typeHasGoStringMethod(t) || isConcreteGoErrorValue(t)
			return anyFormatArm{expr: `format!("{}", v)`, text: text, fields: !text}, true
		}
		if anyFormatTypeIsLocalNamedBasic(t) {
			return anyFormatArm{expr: `format!("{}", v)`, text: typeHasGoStringMethod(t) || isConcreteGoErrorValue(t), namedBasic: true}, true
		}
		if anyFormatTypeIsLocalNamedCollection(t) && (typeHasGoStringMethod(t) || isConcreteGoErrorValue(t)) {
			// A named slice, array or map with a String or Error method:
			// its Display calls the method (DEV-234).
			return anyFormatArm{expr: `format!("{}", v)`, text: true}, true
		}
		if anyFormatTypeIsLocalNamedCollection(t) && !isConcreteGoErrorValue(t) && namedCollectionHasGeneratedDisplay(t) {
			// A named slice, array or map prints through the Display of
			// its newtype, as the typed print path does.
			return anyFormatArm{expr: `format!("{}", v)`}, true
		}
	case *types.Pointer:
		if arm, ok := anyFormatScalarPointerArm(t); ok {
			return arm, true
		}
		// fmt calls String only when it returns string itself: a String
		// that returns a defined string type is no fmt.Stringer.
		if anyFormatTypeIsLocalNamedCollection(t.Elem()) && (typeIsFmtStringer(t) || isConcreteGoErrorValue(t)) {
			// A pointer to a named slice, array or map with a String or
			// Error method prints through the method; fmt prints a nil one as
			// <nil>, since the method cannot be called on it. A
			// pointer-receiver String is the pointee's __go_pointer_text,
			// as its Display prints its value (#467).
			var expr strings.Builder
			writeCopiedPointeeMatch(&expr, "v", pointeeTextExpr(t.Elem(), "__pointee"))
			return anyFormatArm{expr: expr.String(), text: true}, true
		}
		if elemNamed, ok := types.Unalias(t.Elem()).(*types.Named); ok && anyFormatTypeIsLocalNamedCollection(elemNamed) && namedCollectionHasGeneratedDisplay(elemNamed) && !typeIsFmtStringer(t) && !isConcreteGoErrorValue(t) {
			// A pointer to a named slice, array or map prints as & and
			// the collection, as a pointer to a struct does; inside
			// another value, as its address (#520). The collection is
			// printed from a copy, with the cell's lock released, since
			// an element's String can read it again through the pointer.
			var expr strings.Builder
			writeFormatAnyPointer(&expr)
			writeCopiedPointeeMatch(&expr, "v", `format!("&{}", __pointee)`)
			expr.WriteString(")")
			return anyFormatArm{expr: expr.String(), needsFormatPointer: true}, true
		}
		if anyFormatTypeIsLocalStruct(t.Elem()) {
			var expr strings.Builder
			if typeIsFmtStringer(t) || isConcreteGoErrorValue(t) {
				// Go prints a pointer that has a String or Error method
				// through that method, wherever the pointer sits. The
				// pointee's Display calls the method, or for a
				// pointer-receiver String, its __go_pointer_text (#467).
				writeCopiedPointeeMatch(&expr, "v", pointeeTextExpr(t.Elem(), "__pointee"))
				return anyFormatArm{expr: expr.String(), text: true}, true
			}
			// go_format_any_pointer expands the pointee only when the
			// pointer is the value being printed. Inside another value it
			// prints the address, as Go does, so a value that points back
			// to itself does not print forever. The nil check there must
			// not wait for the handle: the expansion that reached it may be
			// holding it.
			writeFormatAnyPointer(&expr)
			writeCopiedPointeeMatch(&expr, "v", `format!("&{}", __pointee)`)
			expr.WriteString(")")
			// %+v of the pointer is & and the struct with its field names.
			var fields strings.Builder
			writeCopiedPointeeMatch(&fields, "v", `format!("&{:#}", __pointee)`)
			return anyFormatArm{expr: expr.String(), needsFormatPointer: true, fieldsExpr: fields.String()}, true
		}
	case *types.Slice:
		if anyFormatElemImplementsDisplay(t.Elem()) {
			return anyFormatArm{expr: "format_slice(v)", needsFormatSlice: true}, true
		}
		if expr, ok := anyFormatNestedAnySliceExpr(t); ok {
			return anyFormatArm{expr: expr}, true
		}
	case *types.Array:
		// An array of scalars is boxed as the Rust array itself.
		if anyArrayHasCloneableScalars(t) && anyFormatElemImplementsDisplay(t.Elem()) {
			_, flat := types.Unalias(t.Elem()).(*types.Basic)
			return anyFormatArm{expr: "format_slice_values(&v[..])", needsFormatSlice: true, elements: flat}, true
		}
	case *types.Struct:
		// An anonymous struct has a Display that prints as %v and %+v do.
		if _, ok := anonymousStructRustType(t); ok {
			return anyFormatArm{expr: `format!("{}", v)`, fields: true}, true
		}
	case *types.Map:
		if anyFormatKeyIsOrderedBasic(t.Key()) && anyFormatElemImplementsDisplay(t.Elem()) {
			return anyFormatArm{expr: "format_map(v)", needsFormatMap: true}, true
		}
		// map[string]any: each value prints as a value inside the map, as
		// the typed print path prints the map (#431).
		if anyFormatKeyIsOrderedBasic(t.Key()) && isEmptyInterfaceType(t.Elem()) {
			return anyFormatArm{expr: "format_any_map(v)", needsFormatMap: true}, true
		}
		// map[string][]int: each slice prints through its Display, and a
		// nil one as [], as the typed print path prints it.
		if slice, ok := types.Unalias(t.Elem()).(*types.Slice); ok && anyFormatKeyIsOrderedBasic(t.Key()) && anyFormatElemImplementsDisplay(slice.Elem()) {
			return anyFormatArm{expr: `format_map_nil(v, "[]")`, needsFormatMap: true}, true
		}
	}
	return anyFormatArm{}, false
}

// anyFormatNestedAnySliceExpr prints a [][]any, or a deeper slice of []any
// rows, boxed as its handle: each row as format_any_slice prints one, in
// brackets of the outer slice's own (#374). The rows are copied out of the
// handle first, so an element's String method may read the same slice; the
// copy is a GoSlice header that shares the rows, so it needs GoSlice mode.
func anyFormatNestedAnySliceExpr(t *types.Slice) (string, bool) {
	if !goSliceModeEnabled() {
		return "", false
	}
	depth := 0
	elem := types.Type(t)
	for {
		slice, ok := types.Unalias(elem).(*types.Slice)
		if !ok {
			return "", false
		}
		if isEmptyInterfaceType(slice.Elem()) {
			break
		}
		depth++
		elem = slice.Elem()
	}
	if depth == 0 {
		return "", false
	}
	var rows func(value string, level int) string
	rows = func(value string, level int) string {
		row := "__any_row_" + strconv.Itoa(level)
		cell := "format!(\"[{}]\", " + row + ".iter().map(|__e| format_any_nested(__e.as_ref())).collect::<Vec<String>>().join(\" \"))"
		if level < depth {
			cell = rows(row, level+1)
		}
		return "format!(\"[{}]\", " + value + ".iter().map(|" + row + "| " + cell + ").collect::<Vec<String>>().join(\" \"))"
	}
	var expr strings.Builder
	expr.WriteString("{ let __any_rows_copy = { let __any_rows_guard = v")
	WriteBorrowMethod(&expr, false)
	expr.WriteString("; (*__any_rows_guard).clone() }; match __any_rows_copy { Some(__any_rows) => ")
	expr.WriteString(rows("__any_rows", 1))
	expr.WriteString(`, None => "[]".to_string() } }`)
	return expr.String(), true
}

// anyFormatTypeIsLocalStruct reports whether typ is a struct type declared at
// package level in the package being transpiled. Those always get a Display
// impl that prints the way Go's %v does, and a helper can name them.
func anyFormatTypeIsLocalStruct(typ types.Type) bool {
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return false
	}
	if args := named.TypeArgs(); args != nil && args.Len() > 0 {
		return false
	}
	if _, ok := named.Underlying().(*types.Struct); !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	// A struct of another package translated from source has the same
	// Display, exported or not: a dependency can hand out a value of its
	// unexported struct type, and the program box it (#358).
	if pkg := named.Obj().Pkg(); pkg != typeInfo.pkg && !anyFormatPackageIsTranslated(pkg) {
		return false
	}
	return named.Obj().Parent() == named.Obj().Pkg().Scope()
}

// anyFormatPackageIsTranslated reports whether pkg is a package of the
// program that is translated from source, whose types get the Display impls
// the program's own types get.
func anyFormatPackageIsTranslated(pkg *types.Package) bool {
	if pkg == nil || isStubBackedStdlibPackagePath(pkg.Path()) {
		return false
	}
	ctx := GetTranspileContext()
	if ctx == nil || ctx.PackageMapping == nil {
		return false
	}
	_, ok := ctx.PackageMapping[pkg.Path()]
	return ok
}

// anyFormatTypeIsLocalNamedBasic reports whether typ is a type the package
// declares with a basic underlying type, "type Level int". Its newtype
// implements Display: through String when the type has one, otherwise as
// the value it holds, which is how Go prints both (DEV-47).
// anyFormatTypeIsLocalNamedCollection reports whether typ is a named slice,
// array or map type of the package being written, or one declared at the
// top level of another package translated from source, which gives it the
// same Display (#582).
func anyFormatTypeIsLocalNamedCollection(typ types.Type) bool {
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return false
	}
	if args := named.TypeArgs(); args != nil && args.Len() > 0 {
		return false
	}
	switch named.Underlying().(type) {
	case *types.Slice, *types.Array, *types.Map:
	default:
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	if pkg := named.Obj().Pkg(); pkg != typeInfo.pkg {
		return anyFormatPackageIsTranslated(pkg) && named.Obj().Parent() == pkg.Scope()
	}
	return true
}

func anyFormatTypeIsLocalNamedBasic(typ types.Type) bool {
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return false
	}
	if args := named.TypeArgs(); args != nil && args.Len() > 0 {
		return false
	}
	basic, ok := named.Underlying().(*types.Basic)
	if !ok || basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) == 0 {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	// A package translated from source gives its types the same Display, as
	// time does time.Duration, and an unexported one too: a dependency can
	// hand out a value of its unexported type, as func New() tally does,
	// and the program box it (#358).
	if pkg := named.Obj().Pkg(); pkg != typeInfo.pkg && isStubBackedStdlibPackagePath(pkg.Path()) {
		return false
	}
	// One declared in a function is a newtype as well.
	return named.Obj().Parent() == named.Obj().Pkg().Scope() || isLocalScalarNewtype(named.Obj())
}

func anyFormatElemImplementsDisplay(typ types.Type) bool {
	if basic, ok := types.Unalias(typ).(*types.Basic); ok {
		return basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) != 0 &&
			basic.Info()&types.IsUntyped == 0
	}
	// A defined basic type, type tally int, has a Display that prints as Go
	// does, through its String method when it has one.
	return anyFormatTypeIsLocalStruct(typ) || anyFormatTypeIsLocalNamedBasic(typ)
}

// writeFormatAnyPointer opens a go_format_any_pointer call for the pointer
// v, up to its expansion closure. The nil check must not wait for the
// handle: the expansion that reached it may be holding it.
func writeFormatAnyPointer(expr *strings.Builder) {
	if NeedsConcurrentWrapper() {
		expr.WriteString("go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || ")
	} else {
		expr.WriteString("go_format_any_pointer(nested, Rc::as_ptr(v) as *const (), || v.try_borrow().map(|__guard| __guard.is_none()).unwrap_or(false), || ")
	}
}

// writeCopiedPointeeMatch writes a match on a copy of what the cell of the
// pointer handle holds, taken with the cell's lock released: someArm with
// __pointee for a value, <nil> for a nil pointer. The pointee's Display can
// call its String or Error, which can read it again through another pointer
// (#539). A struct's copy shares its fields' storage, so a method that
// writes a field through its receiver writes the pointee's.
func writeCopiedPointeeMatch(expr *strings.Builder, handle, someArm string) {
	expr.WriteString("match { let __pointee = (*" + handle)
	WriteBorrowMethod(expr, false)
	expr.WriteString(").clone(); __pointee } { Some(__pointee) => " + someArm + `, None => "<nil>".to_string() }`)
}

// anyFormatKeyIsOrderedBasic reports whether typ is a key type format_map can
// print in Go's order. Go prints a map sorted by key: integers and strings in
// their own order, false before true. Rust orders all three the same way.
func anyFormatKeyIsOrderedBasic(typ types.Type) bool {
	basic, ok := types.Unalias(typ).(*types.Basic)
	return ok && basic.Info()&(types.IsBoolean|types.IsInteger|types.IsString) != 0 && basic.Info()&types.IsUntyped == 0
}

// anyFormatScalarPointerArm prints a pointer to a number, a string or a
// bool, or to a type defined as one, as fmt does: as its address, or <nil>,
// at any depth, since fmt expands only a pointer to a struct, an array, a
// slice or a map. A pointer whose method set has String or Error prints
// through that method, as the pointee does (#520).
func anyFormatScalarPointerArm(ptr *types.Pointer) (anyFormatArm, bool) {
	elem := types.Unalias(ptr.Elem())
	switch e := elem.(type) {
	case *types.Basic:
		if e.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) == 0 {
			return anyFormatArm{}, false
		}
	case *types.Named:
		if !anyFormatTypeIsLocalNamedBasic(e) {
			return anyFormatArm{}, false
		}
	default:
		return anyFormatArm{}, false
	}
	var expr strings.Builder
	if method := scalarPointerTextMethod(ptr); method != nil {
		writeScalarPointerTextMethodCall(&expr, method)
		return anyFormatArm{expr: expr.String(), text: true}, true
	}
	// The cell a nil pointer holds is empty. One that is locked, as by an
	// expansion that reached it, holds a value.
	if NeedsConcurrentWrapper() {
		expr.WriteString(`if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }`)
	} else {
		expr.WriteString(`if v.try_borrow().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Rc::as_ptr(v)) }`)
	}
	return anyFormatArm{expr: expr.String()}, true
}

// writeScalarPointerTextMethodCall prints a pointer to a defined scalar
// through its Error or String method, as fmt does. No lock of the pointee's
// cell is held while the method runs, since the method can read the pointee
// again through another pointer:
//   - A method written for a nil receiver, one that compares it with nil
//     or never reads it, is called through its nil-receiver helper with the
//     pointer itself.
//   - A pointer-receiver method runs on a copy of the pointee that shares
//     its storage, so a write through the receiver reaches the variable. One
//     that has no name for its receiver runs for a nil pointer too, on a
//     zero value it cannot read.
//   - A value-receiver method runs on a copy of the value.
//
// The method is the one fmt chooses, Error before String, called directly.
//
// Otherwise a nil pointer prints <nil>, as fmt prints it when the method
// panics on the nil receiver.
func writeScalarPointerTextMethodCall(expr *strings.Builder, method *types.Func) {
	if methodHasPointerReceiver(method) && nilAwareMethodHelpers[methodOverrideKey(method)] {
		expr.WriteString("(*")
		expr.WriteString(nilPointerReceiverMethodHelperName(method))
		expr.WriteString("(v.clone())")
		WriteBorrowMethod(expr, false)
		expr.WriteString(".as_ref().unwrap()).clone()")
		return
	}
	expr.WriteString("{ let __pointee = (*v")
	WriteBorrowMethod(expr, false)
	// The method is called directly, not through the newtype's Display,
	// which calls String before Error and calls it on a clone.
	call := func(receiver string) string {
		var text strings.Builder
		text.WriteString("(*" + receiver + "." + rustMethodNameForTypesFunc(method) + "()")
		WriteBorrowMethod(&text, false)
		text.WriteString(".as_ref().unwrap()).clone()")
		return text.String()
	}
	if !methodHasPointerReceiver(method) {
		expr.WriteString(").clone(); match __pointee { Some(mut __receiver) => " + call("__receiver") + `, None => "<nil>".to_string() } }`)
		return
	}
	// The newtype's clone has storage of its own; the copy takes the
	// pointee's.
	expr.WriteString(").as_ref().map(|__n| { let mut __shared = __n.clone(); __shared.0 = __n.0.clone(); __shared }); ")
	if name := method.Type().(*types.Signature).Recv().Name(); name == "" || name == "_" {
		expr.WriteString("let mut __receiver = __pointee.unwrap_or_default(); " + call("__receiver") + " }")
		return
	}
	expr.WriteString("match __pointee { Some(mut __receiver) => " + call("__receiver") + `, None => "<nil>".to_string() } }`)
}

// scalarPointerTextMethod is the method fmt prints ptr through: its Error,
// or else its String, or nil when it has neither with fmt's signature.
func scalarPointerTextMethod(ptr *types.Pointer) *types.Func {
	methods := types.NewMethodSet(ptr)
	for _, name := range []string{"Error", "String"} {
		selection := methods.Lookup(nil, name)
		if selection == nil {
			continue
		}
		method, ok := selection.Obj().(*types.Func)
		if !ok {
			continue
		}
		// fmt asks for error and fmt.Stringer, whose methods return
		// string itself: Error() int or String() Label is neither.
		if sig, ok := method.Type().(*types.Signature); ok && sig.Params().Len() == 0 && sig.Results().Len() == 1 && types.Identical(sig.Results().At(0).Type(), types.Typ[types.String]) {
			return method
		}
	}
	return nil
}
