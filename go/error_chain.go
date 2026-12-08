package main

import (
	"go/ast"
	"go/types"
	"sort"
	"strings"
)

// The errors fmt.Errorf builds with %w and errors.Join builds, and the walk
// over them that errors.Is, errors.As and errors.Unwrap make. Registry row:
// errors-chain in docs/bridge_debt.md.

// errorChainUnwrapArms writes, for each error type of the package with an
// Unwrap() error method whose receiver is not written mutably, the step of
// go_error_chain that follows that method.
func errorChainUnwrapArms() string {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return ""
	}
	var arms strings.Builder
	writeErrorChainUnwrapArmsForPackage(&arms, typeInfo.pkg, true)
	// An error from a translated package the program imports, such as
	// strconv's *NumError, wraps another error that errors.Is must reach.
	if ctx := GetTranspileContext(); ctx != nil && ctx.PackageMapping != nil {
		imports := append([]*types.Package(nil), typeInfo.pkg.Imports()...)
		sort.Slice(imports, func(i, j int) bool { return imports[i].Path() < imports[j].Path() })
		for _, imported := range imports {
			if _, mapped := ctx.PackageMapping[imported.Path()]; mapped {
				writeErrorChainUnwrapArmsForPackage(&arms, imported, false)
			}
		}
	}
	return arms.String()
}

// writeErrorChainUnwrapArmsForPackage writes, for each error type of pkg
// with an Unwrap() error method whose receiver is not written mutably, the
// step of go_error_chain that follows that method. Another package's types
// count only when exported.
func writeErrorChainUnwrapArmsForPackage(arms *strings.Builder, pkg *types.Package, current bool) {
	errorType := types.Universe.Lookup("error").Type()
	scope := pkg.Scope()
	for _, name := range scope.Names() {
		typeName, ok := scope.Lookup(name).(*types.TypeName)
		if !ok || typeName.IsAlias() || (!current && !typeName.Exported()) {
			continue
		}
		// A type the translated package doesn't write, as DCE leaves out
		// strconv's NumError when nothing makes one, has no arm.
		if sourceMappedDeclIsPruned(typeName) {
			continue
		}
		named, ok := typeName.Type().(*types.Named)
		if !ok || named.TypeParams().Len() > 0 {
			continue
		}
		if _, isInterface := named.Underlying().(*types.Interface); isInterface {
			continue
		}
		if !types.Implements(named, errorType.Underlying().(*types.Interface)) && !types.Implements(types.NewPointer(named), errorType.Underlying().(*types.Interface)) {
			continue
		}
		obj, _, _ := types.LookupFieldOrMethod(types.NewPointer(named), true, pkg, "Unwrap")
		fn, ok := obj.(*types.Func)
		if !ok {
			continue
		}
		sig := fn.Type().(*types.Signature)
		if sig.Params().Len() != 0 || sig.Results().Len() != 1 || !isGoErrorType(sig.Results().At(0).Type()) {
			continue
		}
		mutable, known := packageMethodReceiverMutability[packageMethodReceiverMutabilityKey(pkg.Path(), named.Obj().Name(), "Unwrap")]
		if !known && current {
			// The main package is registered as "main".
			mutable, known = packageMethodReceiverMutability[packageMethodReceiverMutabilityKey("main", named.Obj().Name(), "Unwrap")]
		}
		if !known || mutable {
			continue
		}
		arms.WriteString("        if let Some(__v) = e.downcast_ref::<")
		arms.WriteString(goTypesTypeToRust(named))
		arms.WriteString(">() { if let Some(__c) = (*__v.")
		arms.WriteString(rustMethodNameForTypesFunc(fn))
		arms.WriteString("()")
		WriteBorrowMethod(arms, false)
		arms.WriteString(").clone() { stack.push(__c); } }\n")
	}
}

// errorIsMethodArms writes, for each error type of the package and of the
// translated packages it imports with an Is(error) bool method whose
// receiver is not written mutably, the step of go_error_is_method that asks
// that method, as errors.Is does of each error in the chain (#621).
func errorIsMethodArms() string {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return ""
	}
	var arms strings.Builder
	writeErrorIsMethodArmsForPackage(&arms, typeInfo.pkg, true)
	if ctx := GetTranspileContext(); ctx != nil && ctx.PackageMapping != nil {
		imports := append([]*types.Package(nil), typeInfo.pkg.Imports()...)
		sort.Slice(imports, func(i, j int) bool { return imports[i].Path() < imports[j].Path() })
		for _, imported := range imports {
			if _, mapped := ctx.PackageMapping[imported.Path()]; mapped {
				writeErrorIsMethodArmsForPackage(&arms, imported, false)
			}
		}
	}
	return arms.String()
}

func writeErrorIsMethodArmsForPackage(arms *strings.Builder, pkg *types.Package, current bool) {
	errorIface := types.Universe.Lookup("error").Type().Underlying().(*types.Interface)
	scope := pkg.Scope()
	for _, name := range scope.Names() {
		typeName, ok := scope.Lookup(name).(*types.TypeName)
		if !ok || typeName.IsAlias() || (!current && !typeName.Exported()) || sourceMappedDeclIsPruned(typeName) {
			continue
		}
		named, ok := typeName.Type().(*types.Named)
		if !ok || named.TypeParams().Len() > 0 {
			continue
		}
		if _, isInterface := named.Underlying().(*types.Interface); isInterface {
			continue
		}
		if !types.Implements(named, errorIface) && !types.Implements(types.NewPointer(named), errorIface) {
			continue
		}
		obj, _, _ := types.LookupFieldOrMethod(types.NewPointer(named), true, pkg, "Is")
		fn, ok := obj.(*types.Func)
		if !ok {
			continue
		}
		sig := fn.Type().(*types.Signature)
		if sig.Params().Len() != 1 || !isGoErrorType(sig.Params().At(0).Type()) || sig.Results().Len() != 1 {
			continue
		}
		if basic, ok := sig.Results().At(0).Type().(*types.Basic); !ok || basic.Kind() != types.Bool {
			continue
		}
		mutable, known := packageMethodReceiverMutability[packageMethodReceiverMutabilityKey(pkg.Path(), named.Obj().Name(), "Is")]
		if !known && current {
			mutable, known = packageMethodReceiverMutability[packageMethodReceiverMutabilityKey("main", named.Obj().Name(), "Is")]
		}
		if !known || mutable {
			continue
		}
		arms.WriteString("    if let Some(__v) = e.downcast_ref::<")
		arms.WriteString(goTypesTypeToRust(named))
		arms.WriteString(">() { if ")
		if signatureReturnsBareScalar(sig) {
			arms.WriteString("__v.")
			arms.WriteString(rustMethodNameForTypesFunc(fn))
			arms.WriteString("(")
			WriteWrapperOptionPrefix(arms)
			arms.WriteString("Some(target.clone())")
			WriteWrapperOptionSuffix(arms)
			arms.WriteString(")")
		} else {
			arms.WriteString("(*__v.")
			arms.WriteString(rustMethodNameForTypesFunc(fn))
			arms.WriteString("(")
			WriteWrapperOptionPrefix(arms)
			arms.WriteString("Some(target.clone())")
			WriteWrapperOptionSuffix(arms)
			arms.WriteString(")")
			WriteBorrowMethod(arms, false)
			arms.WriteString(".as_ref().unwrap())")
		}
		arms.WriteString(" { return true; } }\n")
	}
}

// errorValueEqualityArms writes, for each error type that errors compare
// by value (valueComparedErrorTypes), the step of go_error_value_eq that
// compares two errors of that type by value, as == on two errors does in
// Go. A pointer error is the same error only when it is the same pointer.
func errorValueEqualityArms() string {
	var arms strings.Builder
	for _, named := range valueComparedErrorTypes() {
		if pointerBoxedErrorTypes[named.Obj()] {
			continue
		}
		rustType := goTypesTypeToRust(named)
		arms.WriteString("    if let (Some(__a), Some(__b)) = (e.downcast_ref::<")
		arms.WriteString(rustType)
		arms.WriteString(">(), target.downcast_ref::<")
		arms.WriteString(rustType)
		arms.WriteString(">()) { return __a == __b; }\n")
	}
	for _, identity := range pointerIdentityErrorTypes() {
		// Two conversions of one *T to error box copies of the T, which
		// share its fields' cells: they are one error, as their pointers
		// are one pointer (#527).
		arms.WriteString("    if let (Some(__a), Some(__b)) = (e.downcast_ref::<")
		arms.WriteString(identity.rustType)
		arms.WriteString(">(), target.downcast_ref::<")
		arms.WriteString(identity.rustType)
		arms.WriteString(">()) { return ")
		arms.WriteString(GetOuterWrapperType())
		arms.WriteString("::ptr_eq(&__a.")
		arms.WriteString(identity.field)
		arms.WriteString(", &__b.")
		arms.WriteString(identity.field)
		arms.WriteString("); }\n")
		if goPointerErrorGenerated() {
			// A *T converted to error from an interface value holds the
			// pointer itself (GoPointerError): it is the same error as a
			// copy of the T it points to, or as another such conversion of
			// that pointer.
			pointerType := "GoPointerError<" + identity.rustType + ">"
			pointee := func(side string) string {
				var b strings.Builder
				b.WriteString(side)
				b.WriteString(".handle")
				WriteBorrowMethod(&b, false)
				return b.String()
			}
			arms.WriteString("    if let (Some(__a), Some(__b)) = (e.downcast_ref::<")
			arms.WriteString(pointerType)
			arms.WriteString(">(), target.downcast_ref::<")
			arms.WriteString(pointerType)
			arms.WriteString(">()) { return ")
			arms.WriteString(GetOuterWrapperType())
			arms.WriteString("::ptr_eq(&__a.handle, &__b.handle); }\n")
			arms.WriteString("    if let (Some(__a), Some(__b)) = (e.downcast_ref::<")
			arms.WriteString(pointerType)
			arms.WriteString(">(), target.downcast_ref::<")
			arms.WriteString(identity.rustType)
			arms.WriteString(">()) { return " + pointee("__a") + ".as_ref().map_or(false, |__a| ")
			arms.WriteString(GetOuterWrapperType())
			arms.WriteString("::ptr_eq(&__a." + identity.field + ", &__b." + identity.field + ")); }\n")
			arms.WriteString("    if let (Some(__a), Some(__b)) = (e.downcast_ref::<")
			arms.WriteString(identity.rustType)
			arms.WriteString(">(), target.downcast_ref::<")
			arms.WriteString(pointerType)
			arms.WriteString(">()) { return " + pointee("__b") + ".as_ref().map_or(false, |__b| ")
			arms.WriteString(GetOuterWrapperType())
			arms.WriteString("::ptr_eq(&__a." + identity.field + ", &__b." + identity.field + ")); }\n")
		}
	}
	return arms.String()
}

// goPointerErrorGenerated reports whether the program has GoPointerError,
// the error a *T converted from an interface value is.
func goPointerErrorGenerated() bool {
	helpers := activeHelperTracker()
	return helpers != nil && helpers.needsGoPointerError
}

type pointerIdentityErrorType struct {
	rustType string
	field    string
}

// pointerIdentityErrorTypes gives the struct types whose pointers are
// errors and whose values are not, as P with func (p *P) Error() string,
// of the package being written and the translated packages it imports: a
// *P converted to error is boxed as the P it points to, and the cell of
// one of its fields (pointerIdentityField) tells which P that is.
func pointerIdentityErrorTypes() []pointerIdentityErrorType {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.info == nil {
		return nil
	}
	pkgs := []*types.Package{typeInfo.pkg}
	if ctx := GetTranspileContext(); ctx != nil && ctx.PackageMapping != nil {
		imports := append([]*types.Package(nil), typeInfo.pkg.Imports()...)
		sort.Slice(imports, func(i, j int) bool { return imports[i].Path() < imports[j].Path() })
		for _, imported := range imports {
			if _, mapped := ctx.PackageMapping[imported.Path()]; mapped {
				pkgs = append(pkgs, imported)
			}
		}
	}
	errorIface := types.Universe.Lookup("error").Type().Underlying().(*types.Interface)
	var result []pointerIdentityErrorType
	for i, pkg := range pkgs {
		scope := pkg.Scope()
		for _, name := range scope.Names() {
			typeName, ok := scope.Lookup(name).(*types.TypeName)
			if !ok || typeName.IsAlias() || (i > 0 && !typeName.Exported()) || sourceMappedDeclIsPruned(typeName) {
				continue
			}
			named, ok := typeName.Type().(*types.Named)
			if !ok || named.TypeParams().Len() > 0 {
				continue
			}
			if _, isStruct := named.Underlying().(*types.Struct); !isStruct {
				continue
			}
			if types.Implements(named, errorIface) || !types.Implements(types.NewPointer(named), errorIface) || !errorTypeHasStdErrorImpl(named) {
				continue
			}
			field, ok := pointerIdentityField(types.NewPointer(named))
			if !ok {
				continue
			}
			result = append(result, pointerIdentityErrorType{rustType: goTypesTypeToRust(named), field: field})
		}
	}
	return result
}

// pointerBoxedErrorTypes holds the error types whose pointers the program
// boxes as errors. A *Pair error is boxed as the Pair it points to, and two
// pointers to equal Pairs are not one error, so Pair errors are compared as
// the same error only.
var pointerBoxedErrorTypes = map[types.Object]bool{}

// valueComparedErrorTypes gives the error types that == on errors and
// errors.Is compare by value: comparable types with a value-receiver Error
// method, type Code int or a struct of comparable fields, of the package
// being written and the translated packages it imports. One whose value
// holds an interface is left out, as is one DCE pruned.
func valueComparedErrorTypes() []*types.Named {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.info == nil {
		return nil
	}
	pkgs := []*types.Package{typeInfo.pkg}
	if ctx := GetTranspileContext(); ctx != nil && ctx.PackageMapping != nil {
		imports := append([]*types.Package(nil), typeInfo.pkg.Imports()...)
		sort.Slice(imports, func(i, j int) bool { return imports[i].Path() < imports[j].Path() })
		for _, imported := range imports {
			if _, mapped := ctx.PackageMapping[imported.Path()]; mapped {
				pkgs = append(pkgs, imported)
			}
		}
	}
	errorIface := types.Universe.Lookup("error").Type().Underlying().(*types.Interface)
	var result []*types.Named
	for i, pkg := range pkgs {
		scope := pkg.Scope()
		for _, name := range scope.Names() {
			typeName, ok := scope.Lookup(name).(*types.TypeName)
			if !ok || typeName.IsAlias() || (i > 0 && !typeName.Exported()) || sourceMappedDeclIsPruned(typeName) {
				continue
			}
			named, ok := typeName.Type().(*types.Named)
			if !ok || named.TypeParams().Len() > 0 {
				continue
			}
			switch named.Underlying().(type) {
			case *types.Interface, *types.Pointer:
				continue
			}
			if !types.Implements(named, errorIface) || !errorTypeHasStdErrorImpl(named) || !types.Comparable(named) || typeHoldsInterface(named, nil) || typeHoldsStructOfAnotherPackage(named.Underlying(), pkg, nil) || typeHoldsPointerInArray(named.Underlying(), false, nil) || typeHoldsValueWithoutEquality(named, true, nil) {
				continue
			}
			result = append(result, named)
		}
	}
	return result
}

// errorTypeHasStdErrorImpl reports whether named gets an impl of StdError,
// which a downcast to it needs: it declares Error() string itself, or it is
// a struct embedding error. A type whose Error is promoted from an embedded
// struct, as Outer struct{ Leaf } has, gets none.
func errorTypeHasStdErrorImpl(named *types.Named) bool {
	for i := 0; i < named.NumMethods(); i++ {
		method := named.Method(i)
		if method.Name() != "Error" {
			continue
		}
		sig, ok := method.Type().(*types.Signature)
		if !ok || sig.Params().Len() != 0 || sig.Results().Len() != 1 {
			continue
		}
		if result, ok := types.Unalias(sig.Results().At(0).Type()).(*types.Basic); ok && result.Kind() == types.String {
			return true
		}
	}
	if st, ok := named.Underlying().(*types.Struct); ok {
		errorType := types.Universe.Lookup("error").Type()
		for i := 0; i < st.NumFields(); i++ {
			if field := st.Field(i); field.Embedded() && types.Identical(field.Type(), errorType) {
				return true
			}
		}
	}
	return false
}

// markValueComparedErrorStructs marks the error structs errors compare by
// value comparable, with the package structs their fields hold, so they
// derive PartialEq.
func markValueComparedErrorStructs(comparable map[string]bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return
	}
	for _, named := range valueComparedErrorTypes() {
		if _, isStruct := named.Underlying().(*types.Struct); isStruct && named.Obj().Pkg() == typeInfo.pkg {
			markComparableStructWithFields(comparable, named, typeInfo.pkg)
		}
	}
}

// typeHoldsStructOfAnotherPackage reports whether a value of typ holds a
// struct declared in a package other than pkg, or a generic one, as
// Failure{D dep.Detail} does. markComparableStructWithFields gives such a
// struct no equality, so errors.Is still compares the error as the same
// error only.
func typeHoldsStructOfAnotherPackage(typ types.Type, pkg *types.Package, seen map[*types.Named]bool) bool {
	if seen == nil {
		seen = map[*types.Named]bool{}
	}
	switch t := types.Unalias(typ).(type) {
	case *types.Named:
		if seen[t] {
			return false
		}
		seen[t] = true
		if _, isStruct := t.Underlying().(*types.Struct); isStruct && (t.Obj() == nil || t.Obj().Pkg() != pkg || t.TypeArgs().Len() > 0) {
			return true
		}
		return typeHoldsStructOfAnotherPackage(t.Underlying(), pkg, seen)
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if typeHoldsStructOfAnotherPackage(t.Field(i).Type(), pkg, seen) {
				return true
			}
		}
	case *types.Array:
		return typeHoldsStructOfAnotherPackage(t.Elem(), pkg, seen)
	}
	return false
}

// typeHoldsPointerInArray reports whether a value of typ holds a pointer in
// an array, as Failure{P [1]*int} does. A struct's equality compares its
// own pointer fields by address, but the derived equality of an array
// compares what its pointers point to, so errors.Is still compares such an
// error as the same error only.
func typeHoldsPointerInArray(typ types.Type, inArray bool, seen map[*types.Named]bool) bool {
	if seen == nil {
		seen = map[*types.Named]bool{}
	}
	switch t := types.Unalias(typ).(type) {
	case *types.Pointer:
		return inArray
	case *types.Named:
		if seen[t] {
			return false
		}
		seen[t] = true
		return typeHoldsPointerInArray(t.Underlying(), inArray, seen)
	case *types.Array:
		return typeHoldsPointerInArray(t.Elem(), true, seen)
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if typeHoldsPointerInArray(t.Field(i).Type(), inArray, seen) {
				return true
			}
		}
	}
	return false
}

// typeHoldsValueWithoutEquality reports whether typ is or holds a value
// whose Rust type gets no equality, so errors.Is still compares an error of
// typ as the same error only:
//   - an anonymous struct, Failure{D struct{ N int }}, which is not one the
//     package compares;
//   - a named array whose cells the generated equality cannot compare, as
//     type Failure [1]Detail, a named array of structs;
//   - a defined channel or pointer type, as type Signal chan int.
//
// top says typ is the error type itself, whose own struct is the one its
// declaration names.
func typeHoldsValueWithoutEquality(typ types.Type, top bool, seen map[*types.Named]bool) bool {
	if seen == nil {
		seen = map[*types.Named]bool{}
	}
	switch t := types.Unalias(typ).(type) {
	case *types.Named:
		if seen[t] {
			return false
		}
		seen[t] = true
		switch u := t.Underlying().(type) {
		case *types.Array:
			return !namedArrayCellsCompare(t) || typeHoldsValueWithoutEquality(u.Elem(), false, seen)
		case *types.Struct:
			return typeHoldsValueWithoutEquality(u, true, seen)
		case *types.Chan, *types.Pointer:
			// type Signal chan int and type Ref *int are newtypes with
			// no equality of their own.
			return true
		case *types.Basic:
			// Neither has type Code complex128 nor type Address
			// unsafe.Pointer; a struct holding one has no equality either.
			return u.Info()&types.IsComplex != 0 || u.Kind() == types.UnsafePointer
		}
	case *types.Struct:
		if !top {
			return true
		}
		for i := 0; i < t.NumFields(); i++ {
			if typeHoldsValueWithoutEquality(t.Field(i).Type(), false, seen) {
				return true
			}
		}
	case *types.Array:
		return typeHoldsValueWithoutEquality(t.Elem(), false, seen)
	}
	return false
}

// typeHoldsInterface reports whether a value of typ holds an interface, as
// a struct embedding error does. Go compares such a struct by the dynamic
// values its interfaces hold, which its Rust struct has no equality for,
// so errors.Is still compares it as the same error only.
func typeHoldsInterface(typ types.Type, seen map[types.Type]bool) bool {
	if seen == nil {
		seen = map[types.Type]bool{}
	}
	if seen[typ] {
		return false
	}
	seen[typ] = true
	switch t := types.Unalias(typ).Underlying().(type) {
	case *types.Interface:
		return true
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if typeHoldsInterface(t.Field(i).Type(), seen) {
				return true
			}
		}
	case *types.Array:
		return typeHoldsInterface(t.Elem(), seen)
	}
	return false
}

// goErrorValueEqCode is go_error_value_eq with the comparisons of arms, for
// errors of the payload type. The arms go in as they are: a placeholder
// replaced in them would also change a type name that spells it, as
// ERRCode does.
func goErrorValueEqCode(arms, payload string) string {
	return `
// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &` + payload + `, target: &` + payload + `) -> bool {
` + arms + `    false
}
`
}

// generateGoErrorValueEqHelper writes go_error_value_eq for the error
// comparisons of a file that does not need the error chain helper, which
// has it already.
func generateGoErrorValueEqHelper(out *strings.Builder) {
	arms := errorValueEqualityArms()
	out.WriteString(goErrorValueEqCode(arms, rustErrorPayloadType()))
}

// externalErrorChainUnwrapArms follows the cause stored by the native os.Open
// adapter when its consumer uses the external representation of io/fs.PathError.
func externalErrorChainUnwrapArms() string {
	needsPathError := currentExternalTypeStubs()["fs_PathError"]
	if !needsPathError {
		needsPathError = osStubReturnsPathError(currentExternalPackageStubs()["os"])
	}
	if !needsPathError {
		return ""
	}
	var arms strings.Builder
	arms.WriteString("        if let Some(__v) = e.downcast_ref::<fs_PathError>() { if let Some(__c) = (*__v.err")
	WriteBorrowMethod(&arms, false)
	arms.WriteString(").clone() { stack.push(__c); } }\n")
	return arms.String()
}

// goWrapErrorTypeCode is GoWrapError: the error fmt.Errorf with %w and
// errors.Join make. VIS makes it and its fields public where the shared
// stub crate defines it for every crate of the program.
const goWrapErrorTypeCode = `
// An error that wraps others: fmt.Errorf with %w, or errors.Join. many is
// true when it wraps more than one, and then errors.Unwrap does not see it.
#[derive(Debug)]
VISstruct GoWrapError {
    VISmsg: String,
    VISwrapped: Vec<ERR>,
    VISmany: bool,
}

impl std::fmt::Display for GoWrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl StdError for GoWrapError {}
`

// generateGoWrapErrorType writes GoWrapError for the shared stub crate, so
// that every crate of a program wraps errors in the same type.
func generateGoWrapErrorType(out *strings.Builder) {
	TrackImport("Error")
	trackWrapperImports()
	out.WriteString(strings.NewReplacer("VIS", "pub ", "ERR", rustErrorPayloadType()).Replace(goWrapErrorTypeCode))
}

// generateGoErrorChainHelper writes the helpers fmt.Errorf's %w, errors.Is,
// As, Unwrap and Join use. When the shared stub crate defines GoWrapError,
// the crate's helpers use that one instead of defining their own.
func generateGoErrorChainHelper(out *strings.Builder, wrapErrorShared bool) {
	errType := rustErrorPayloadType()
	pointer := rustErrorPointer()
	externalArms := externalErrorChainUnwrapArms()
	userArms := errorChainUnwrapArms() + externalArms
	match := "std::ptr::addr_eq(&**e, &*target)"
	valueArms := errorValueEqualityArms()
	if valueArms != "" {
		match += " || go_error_value_eq(e, &target)"
	}
	isMethod := ""
	if isArms := errorIsMethodArms(); isArms != "" {
		match += " || go_error_is_method(e, &target)"
		isMethod = `
// An error whose type has an Is(error) bool method is the target when the
// method says so, as errors.Is asks of each error in the chain.
fn go_error_is_method(e: &ERR, target: &ERR) -> bool {
` + isArms + `    false
}
`
	}
	nativeIs := ""
	if externalArms != "" || packageStubsUseFilesystemSentinel(currentExternalPackageStubs()) {
		match += " || go_native_error_is(e, &target)"
		nativeIs = `
// A filesystem sentinel of the stub crate (fs.ErrNotExist, ErrExist,
// ErrPermission, and os's names for them): an I/O error of its kind with no
// OS code and Go's text, or none.
fn go_native_error_is_sentinel(e: &std::io::Error) -> bool {
    if e.raw_os_error().is_some() {
        return false;
    }
    let text = match e.kind() {
        std::io::ErrorKind::NotFound => "file does not exist",
        std::io::ErrorKind::AlreadyExists => "file already exists",
        std::io::ErrorKind::PermissionDenied => "permission denied",
        _ => return false,
    };
    e.get_ref().map_or(true, |inner| inner.to_string() == text)
}

// Go compares syscall.Errno values by their numeric code. Its Is method
// additionally recognizes the filesystem sentinel of its kind when it is
// the target.
fn go_native_error_is(err: &ERR, target: &ERR) -> bool {
    let (Some(err), Some(target)) = (
        err.downcast_ref::<std::io::Error>(),
        target.downcast_ref::<std::io::Error>(),
    ) else { return false; };
    if let Some(target_code) = target.raw_os_error() {
        return err.raw_os_error() == Some(target_code);
    }
    go_native_error_is_sentinel(target) && err.kind() == target.kind()
        && (err.raw_os_error().is_some() || go_native_error_is_sentinel(err))
}
`
	}
	wrapType := strings.ReplaceAll(goWrapErrorTypeCode, "VIS", "")
	if wrapErrorShared {
		wrapType = ""
	}
	code := wrapType + `
fn go_error_wrap(msg: String, wrapped: Vec<Option<ERR>>) -> ERR {
    let many = wrapped.len() > 1;
    PTR::new(GoWrapError { msg, wrapped: wrapped.into_iter().flatten().collect(), many }) as ERR
}

fn go_errors_join(errs: Vec<Option<ERR>>) -> Option<ERR> {
    let errs: Vec<ERR> = errs.into_iter().flatten().collect();
    if errs.is_empty() {
        return None;
    }
    let msg = errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n");
    Some(PTR::new(GoWrapError { msg, wrapped: errs, many: true }) as ERR)
}

// err and every error it wraps, depth first, in the order errors.Is and
// errors.As visit them.
fn go_error_chain(err: Option<ERR>) -> Vec<ERR> {
    let mut out = Vec::new();
    let mut stack: Vec<ERR> = err.into_iter().collect();
    while let Some(e) = stack.pop() {
        if let Some(w) = e.downcast_ref::<GoWrapError>() {
            stack.extend(w.wrapped.iter().rev().cloned());
        }
USER_ARMS        out.push(e);
    }
    out
}

fn go_errors_unwrap(err: Option<ERR>) -> Option<ERR> {
    let err = err?;
    if let Some(w) = err.downcast_ref::<GoWrapError>() {
        return if w.many { None } else { w.wrapped.first().cloned() };
    }
    let e = err;
    let mut stack: Vec<ERR> = Vec::new();
USER_ARMS    stack.pop()
}
` + nativeIs + isMethod + `
// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<ERR>, target: Option<ERR>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| ERROR_MATCH),
        _ => false,
    }
}
`
	out.WriteString(strings.NewReplacer("ERROR_MATCH", match, "ERR", errType, "PTR", pointer, "USER_ARMS", userArms).Replace(code))
}

// writeGoErrorOptionValue writes the Option<error> an error expression
// holds: None for nil.
func writeGoErrorOptionValue(out *strings.Builder, expr ast.Expr) bool {
	var handle strings.Builder
	if !writeGoErrorHandleValue(&handle, expr) {
		return false
	}
	out.WriteString("{ let __err_handle = ")
	out.WriteString(handle.String())
	out.WriteString("; let __err_value = (*__err_handle")
	WriteBorrowMethod(out, false)
	out.WriteString(").clone(); __err_value }")
	return true
}

// writeGoErrorHandleFromOption writes an error handle around an Option<error>.
func writeGoErrorHandleFromOption(out *strings.Builder, option string) {
	if NeedsConcurrentWrapper() {
		out.WriteString("Arc::new(")
		out.WriteString(GetInnerWrapperType())
		out.WriteString("::new(")
	} else {
		out.WriteString("Rc::new(RefCell::new(")
	}
	out.WriteString(option)
	out.WriteString("))")
}

func writeGoErrorOptionArgs(out *strings.Builder, args []ast.Expr) bool {
	for i, arg := range args {
		if i > 0 {
			out.WriteString(", ")
		}
		if !writeGoErrorOptionValue(out, arg) {
			return false
		}
	}
	return true
}

func transpileErrorsIs(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) != 2 {
		out.WriteString(`panic!("go2rust: errors.Is takes two errors")`)
		return
	}
	NeedGoErrorChain()
	var args strings.Builder
	if !writeGoErrorOptionArgs(&args, call.Args) {
		out.WriteString(`panic!("go2rust: errors.Is of a value that is not an error")`)
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("go_errors_is(")
	out.WriteString(args.String())
	out.WriteString(")")
	WriteWrapperSuffix(out)
}

func transpileErrorsUnwrap(out *strings.Builder, call *ast.CallExpr) {
	var arg strings.Builder
	if len(call.Args) != 1 || !writeGoErrorOptionValue(&arg, call.Args[0]) {
		out.WriteString(`panic!("go2rust: errors.Unwrap of a value that is not an error")`)
		return
	}
	NeedGoErrorChain()
	writeGoErrorHandleFromOption(out, "go_errors_unwrap("+arg.String()+")")
}

func transpileErrorsJoin(out *strings.Builder, call *ast.CallExpr) {
	NeedGoErrorChain()
	if call.Ellipsis.IsValid() {
		if len(call.Args) != 1 {
			out.WriteString(`panic!("go2rust: errors.Join with a spread list")`)
			return
		}
		var slice strings.Builder
		if ident, ok := call.Args[0].(*ast.Ident); ok {
			slice.WriteString(rustIdentForUseWithCapture(ident))
		} else {
			TranspileExpression(&slice, call.Args[0])
		}
		var option strings.Builder
		option.WriteString("{ let __errs_holder = ")
		option.WriteString(slice.String())
		option.WriteString(".clone(); let __errs_guard = __errs_holder")
		WriteBorrowMethod(&option, false)
		option.WriteString("; go_errors_join(__errs_guard.as_ref().map(|__errs| __errs.iter().map(|__h| (*__h")
		WriteBorrowMethod(&option, false)
		option.WriteString(").clone()).collect()).unwrap_or_default()) }")
		writeGoErrorHandleFromOption(out, option.String())
		return
	}
	var args strings.Builder
	if !writeGoErrorOptionArgs(&args, call.Args) {
		out.WriteString(`panic!("go2rust: errors.Join of a value that is not an error")`)
		return
	}
	writeGoErrorHandleFromOption(out, "go_errors_join(vec!["+args.String()+"])")
}

// errors.As(err, &target) finds the first error in err's chain that holds
// target's type, sets target to it and reports whether there was one. A
// pointer type is found as the pointer an error made from an interface
// value holds, or by its pointee, which is how any other error holds it.
func transpileErrorsAs(out *strings.Builder, call *ast.CallExpr) {
	typeInfo := GetTypeInfo()
	unsupported := func(why string) {
		// The panic has errors.As's type, so the rest of the program builds
		// and the panic happens when the call runs.
		WriteWrapperPrefix(out)
		out.WriteString(`{ let __as_unsupported: bool = panic!("go2rust: errors.As ` + why + `"); __as_unsupported }`)
		WriteWrapperSuffix(out)
	}
	if typeInfo == nil || len(call.Args) != 2 {
		unsupported("needs type information and two arguments")
		return
	}
	unary, ok := unwrapParens(call.Args[1]).(*ast.UnaryExpr)
	if !ok || unary.Op.String() != "&" {
		unsupported("is given a target that is not &variable")
		return
	}
	target, ok := unwrapParens(unary.X).(*ast.Ident)
	if !ok || target.Name == "_" || isPackageGlobalIdent(target) {
		unsupported("is given a target that is not a local variable")
		return
	}
	targetType := typeInfo.GetType(target)
	if targetType == nil {
		unsupported("is given a target of unknown type")
		return
	}
	var err strings.Builder
	if !writeGoErrorOptionValue(&err, call.Args[0]) {
		unsupported("of a value that is not an error")
		return
	}
	pointer, isPointer := types.Unalias(targetType).(*types.Pointer)
	held := targetType
	if isPointer {
		held = pointer.Elem()
	}
	if iface := runtimeErrorInterfaceOf(held); iface != nil && !isPointer {
		writeErrorsAsRuntimeErrorTarget(out, err.String(), target, iface)
		return
	}
	if _, isInterface := types.Unalias(held).Underlying().(*types.Interface); isInterface {
		if isPointer || !writeErrorsAsInterfaceTarget(out, err.String(), target, held) {
			unsupported("with an interface target is not supported")
		}
		return
	}
	NeedGoErrorChain()
	heldRust := goTypesTypeToRust(held)
	WriteWrapperPrefix(out)
	defer WriteWrapperSuffix(out)
	name := rustIdentForUseWithCapture(target)
	if isPointer {
		// An error made from a *T in an interface value, as
		// recover().(error) after panic(&T{...}) is, holds the pointer
		// itself (GoPointerError); the target takes that pointer. Any
		// other holds the pointee, which goes into a pointer of its own.
		NeedGoPointerError()
		out.WriteString("{ let mut __as_found = None; for __as_err in go_error_chain(")
		out.WriteString(err.String())
		out.WriteString(") { if let Some(__as_pointer) = __as_err.downcast_ref::<GoPointerError<")
		out.WriteString(heldRust)
		out.WriteString(">>() { __as_found = Some(__as_pointer.handle.clone()); break; } if let Some(__as_value) = __as_err.downcast_ref::<")
		out.WriteString(heldRust)
		out.WriteString(">() { __as_found = Some(")
		WriteWrapperPrefix(out)
		out.WriteString("__as_value.clone()")
		WriteWrapperSuffix(out)
		out.WriteString("); break; } } match __as_found { Some(new_val) => { ")
		out.WriteString(name)
		out.WriteString(" = new_val; true } None => false } }")
		return
	}
	out.WriteString("{ let mut __as_found = None; for __as_err in go_error_chain(")
	out.WriteString(err.String())
	out.WriteString(") { if let Some(__as_value) = __as_err.downcast_ref::<")
	out.WriteString(heldRust)
	out.WriteString(">() { __as_found = Some(__as_value.clone()); break; } } match __as_found { Some(__as_value) => { *")
	out.WriteString(name)
	WriteBorrowMethod(out, true)
	out.WriteString(" = Some(__as_value); true } None => false } }")
}

// errorsAsLocalInterfaceTarget reports the interface of t in a call
// errors.As(err, &t), when t is a variable of one of the program's
// interfaces.
func errorsAsLocalInterfaceTarget(call *ast.CallExpr) (string, *types.Interface, bool) {
	key, ok := stdlibCallKey(call.Fun)
	if !ok || key != "errors.As" || len(call.Args) != 2 {
		return "", nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return "", nil, false
	}
	unary, ok := unwrapParens(call.Args[1]).(*ast.UnaryExpr)
	if !ok || unary.Op.String() != "&" {
		return "", nil, false
	}
	held := typeInfo.GetType(unary.X)
	ifaceName, ok := localNamedInterfaceTypeNameFromTypes(held)
	if !ok {
		return "", nil, false
	}
	named, ok := types.Unalias(held).(*types.Named)
	if !ok {
		return "", nil, false
	}
	iface, ok := named.Underlying().(*types.Interface)
	if !ok || iface.NumMethods() == 0 {
		return "", nil, false
	}
	return ifaceName, iface, true
}

// writeErrorsAsInterfaceTarget writes errors.As(err, &t) for t of one of the
// program's interfaces, as interface{ Temporary() bool }: the first error in
// the chain whose type implements it, tried with the candidates err.(T)
// tries, is boxed as the interface into t (#628).
func writeErrorsAsInterfaceTarget(out *strings.Builder, errOption string, target *ast.Ident, held types.Type) bool {
	ifaceName, ok := localNamedInterfaceTypeNameFromTypes(held)
	if !ok {
		return false
	}
	named, ok := types.Unalias(held).(*types.Named)
	if !ok {
		return false
	}
	iface, ok := named.Underlying().(*types.Interface)
	if !ok || iface.NumMethods() == 0 {
		return false
	}
	errorType := types.Universe.Lookup("error").Type()
	candidates := localInterfaceAssertionCandidates(iface, errorType)
	NeedGoErrorChain()
	WriteWrapperPrefix(out)
	defer WriteWrapperSuffix(out)
	out.WriteString("{ let mut __as_found = None; for __as_err in go_error_chain(")
	out.WriteString(errOption)
	out.WriteString(") { ")
	for i, candidate := range candidates {
		if i > 0 {
			out.WriteString(" else ")
		}
		out.WriteString("if let Some(typed_val) = __as_err.downcast_ref::<")
		out.WriteString(candidate.rustType)
		out.WriteString(">() { __as_found = Some(")
		writeLocalInterfaceAssertionWrappedCandidateSuccess(out, ifaceName, candidate)
		out.WriteString("); }")
	}
	if len(candidates) > 0 {
		out.WriteString(" if __as_found.is_some() { break; } ")
	}
	out.WriteString("} match __as_found { Some(__as_value) => { let __as_inner = __as_value")
	WriteBorrowMethod(out, true)
	out.WriteString(".take(); *")
	out.WriteString(rustIdentForUseWithCapture(target))
	WriteBorrowMethod(out, true)
	out.WriteString(" = __as_inner; true } None => false } }")
	return true
}
