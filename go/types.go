package main

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"sort"
	"strconv"
	"strings"
)

// Track anonymous struct definitions
var anonymousStructCounter = 0
var anonymousStructs = make(map[string]*ast.StructType)
var anonymousStructTypeMap = make(map[string]string) // maps struct signature to type name
var anonymousStructModuleNames = make(map[string]string)
var anonymousStructAliases = make(map[string]string) // maps package global type aliases to anonymous struct names

// rustIntType is the Rust type of Go's int, which is 64 bits wide on every
// platform the generated code targets.
func rustIntType() string {
	return "i64"
}

func rustUintType() string {
	if strconv.IntSize == 64 {
		return "u64"
	}
	return "u32"
}

func isEmptyInterfaceExpr(expr ast.Expr) bool {
	if ident, ok := expr.(*ast.Ident); ok && ident.Name == "any" {
		return true
	}
	if isNamedEmptyInterfaceTypeExpr(expr) {
		return true
	}
	intf, ok := expr.(*ast.InterfaceType)
	if !ok {
		return false
	}
	if intf.Methods == nil {
		return true
	}
	return len(intf.Methods.List) == 0
}

// isNamedEmptyInterfaceTypeExpr reports whether expr names a defined empty
// interface, Empty in type Empty interface{}, which is any by another name.
func isNamedEmptyInterfaceTypeExpr(expr ast.Expr) bool {
	var name *ast.Ident
	switch e := expr.(type) {
	case *ast.Ident:
		name = e
	case *ast.SelectorExpr:
		name = e.Sel
	default:
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	// expr names a type, not a value of one. An alias of such a type,
	// type Alias = Empty, is written as the alias it is.
	typeName, ok := typeInfo.info.Uses[name].(*types.TypeName)
	if !ok || typeName.IsAlias() {
		return false
	}
	named, ok := types.Unalias(typeName.Type()).(*types.Named)
	if !ok {
		return false
	}
	intf, ok := named.Underlying().(*types.Interface)
	return ok && intf.Empty()
}

func isEmptyInterfaceTypeExpr(expr ast.Expr) bool {
	if isEmptyInterfaceExpr(expr) {
		return true
	}
	typeInfo := GetTypeInfo()
	return typeInfo != nil && isEmptyInterfaceType(typeInfo.GetType(expr))
}

func isEmptyInterfaceType(typ types.Type) bool {
	if typ == nil {
		return false
	}
	unaliased := types.Unalias(typ)
	if _, ok := unaliased.(*types.TypeParam); ok {
		return false
	}
	intf, ok := unaliased.Underlying().(*types.Interface)
	return ok && intf.NumMethods() == 0
}

func typeInfoTypeForTypeExpr(expr ast.Expr) (types.Type, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || expr == nil {
		return nil, false
	}
	if typ := typeInfo.GetType(expr); typ != nil {
		return typ, true
	}
	if typeInfo.info == nil {
		return nil, false
	}
	switch e := expr.(type) {
	case *ast.Ident:
		if obj, ok := typeInfo.info.Uses[e].(*types.TypeName); ok {
			return obj.Type(), true
		}
	case *ast.SelectorExpr:
		if obj, ok := typeInfo.info.Uses[e.Sel].(*types.TypeName); ok {
			return obj.Type(), true
		}
	}
	return nil, false
}

func isInterfaceType(typ types.Type) bool {
	if typ == nil {
		return false
	}
	_, ok := types.Unalias(typ).Underlying().(*types.Interface)
	return ok
}

func localNamedInterfaceTypeName(typ types.Type) (string, bool) {
	named, ok := typ.(*types.Named)
	if !ok || named.Obj() == nil {
		return "", false
	}
	name := named.Obj().Name()
	if !IsInterfaceType(name) {
		return "", false
	}
	_, ok = named.Underlying().(*types.Interface)
	return name, ok
}

func localNamedInterfaceTypeNameFromTypes(typ types.Type) (string, bool) {
	if typ == nil {
		return "", false
	}
	if isGoErrorType(typ) {
		return "", false
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil {
		return "", false
	}
	intf, ok := named.Underlying().(*types.Interface)
	if !ok || intf.NumMethods() == 0 {
		return "", false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || named.Obj().Pkg() != typeInfo.pkg {
		return "", false
	}
	return named.Obj().Name(), true
}

func transpiledNamedInterfaceTypeNameFromTypes(typ types.Type) (string, bool) {
	if typ == nil {
		return "", false
	}
	if isGoErrorType(typ) {
		return "", false
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil {
		return "", false
	}
	intf, ok := named.Underlying().(*types.Interface)
	if !ok || intf.NumMethods() == 0 {
		return "", false
	}
	obj := named.Obj()
	if obj.Pkg() == nil {
		return "", false
	}
	typeInfo := GetTypeInfo()
	if typeInfo != nil && typeInfo.pkg != nil && obj.Pkg() == typeInfo.pkg {
		return obj.Name(), true
	}
	if isStubBackedStdlibPackagePath(obj.Pkg().Path()) {
		return "", false
	}
	return goTypesNamedTypeToRust(named), true
}

func transpiledNamedInterfaceTypeNameFromExpr(expr ast.Expr) (string, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return "", false
	}
	return transpiledNamedInterfaceTypeNameFromTypes(typeInfo.GetType(expr))
}

func localInterfaceNameFromTypeExpr(expr ast.Expr) (string, bool) {
	ident, ok := expr.(*ast.Ident)
	if !ok || !IsInterfaceType(ident.Name) {
		return "", false
	}
	return ident.Name, true
}

func rustAnyTraitObject() string {
	TrackImport("Any")
	if NeedsConcurrentWrapper() {
		return "Box<dyn Any + Send + Sync>"
	}
	return "Box<dyn Any>"
}

// rustInterfaceTraitName is the name of the trait of the package's
// interface named name, which takes another name when the Rust code
// imports name, as it does Any, Display, Debug and Formatter (#469). A name
// already taken stays as it is.
func rustInterfaceTraitName(name string) string {
	if isRustImportedTypeName(name) && (packageTypeIsInterface("", name) || IsInterfaceType(name)) {
		return rustTakenTypeName("", name)
	}
	return name
}

// renamedInterfaceTraitGoName gives the Go name of an interface whose trait
// took the name trait, Display for Display_, in the package that owns the
// trait: the package being written for an empty crate, or the imported
// package that crate is written as. An interface a package itself names
// Display_ keeps its name, and so does its suffix.
func renamedInterfaceTraitGoName(trait, crate string) (string, bool) {
	goName := strings.TrimRight(trait, "_")
	if goName == trait || !isRustImportedTypeName(goName) {
		return "", false
	}
	if crate == "" {
		// An interface declared in a function is registered by name too.
		if (packageTypeIsInterface("", goName) || IsInterfaceType(goName)) && rustTakenTypeName("", goName) == trait {
			return goName, true
		}
		return "", false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return "", false
	}
	// The owning package can be one this package reaches only through
	// another, as the result of factory.New() can be, and its crate is
	// named as every imported crate is.
	seen := map[*types.Package]bool{typeInfo.pkg: true}
	queue := []*types.Package{typeInfo.pkg}
	for len(queue) > 0 {
		pkg := queue[0]
		queue = queue[1:]
		for _, imported := range pkg.Imports() {
			if seen[imported] {
				continue
			}
			seen[imported] = true
			queue = append(queue, imported)
			if RustCrateNameForGoImportPath(imported.Path()) != crate {
				continue
			}
			if packageTypeIsInterface(imported.Path(), goName) && rustTakenTypeName(imported.Path(), goName) == trait {
				return goName, true
			}
		}
	}
	// An interface of a package this package does not import that one of
	// its types implements for the program (crossPackageImplsByTypePackage).
	for _, conversion := range crossPackageImplsByTypePackage[typeInfo.pkg.Path()] {
		obj := conversion.iface.Obj()
		if obj.Name() != goName || RustCrateNameForGoImportPath(obj.Pkg().Path()) != crate {
			continue
		}
		if rustTakenTypeName(obj.Pkg().Path(), goName) == trait {
			return goName, true
		}
	}
	return "", false
}

func rustLocalInterfaceTraitObject(name string) string {
	name = rustInterfaceTraitName(name)
	if NeedsConcurrentWrapper() {
		return "Box<dyn " + name + " + Send + Sync>"
	}
	return "Box<dyn " + name + ">"
}

func rustLocalInterfaceDynType(name string) string {
	name = rustInterfaceTraitName(name)
	if NeedsConcurrentWrapper() {
		return "dyn " + name + " + Send + Sync"
	}
	return "dyn " + name
}

// rustLocalInterfaceParam returns the Rust type used at a function parameter
// boundary for a named Go interface. Named interface params are wrapped in the
// same Arc<GoCell<Option<Box<dyn T>>>> / Rc<RefCell<Option<Box<dyn T>>>> shape
// used elsewhere in the wrapper-handle model, so a Go nil interface lowers to
// a None slot and `x == nil` lowers to an is_none() check.
func rustLocalInterfaceParam(name string) string {
	outerWrapper := GetOuterWrapperType()
	innerWrapper := GetInnerWrapperType()
	trackWrapperImports()
	return outerWrapper + "<" + innerWrapper + "<Option<" + rustLocalInterfaceTraitObject(name) + ">>>"
}

// rustLocalInterfaceParamBare returns the bare `&dyn T` reference form for
// trait-internal helpers (such as `__go_eq_*`) where the value never crosses
// a Go-level parameter boundary and ownership/nilability are not part of the
// contract.
func rustLocalInterfaceParamBare(name string) string {
	name = rustInterfaceTraitName(name)
	if NeedsConcurrentWrapper() {
		return "&(dyn " + name + " + Send + Sync)"
	}
	return "&dyn " + name
}

// traitMethodSuffix returns the snake_case suffix used on per-trait auxiliary
// methods such as `__go_clone_box_<suffix>` and `__go_eq_<suffix>`. The
// supplied trait name may be a simple identifier (current-package interface
// like `Key`) or a qualified Rust path (cross-package interface like
// `example_com_ifaceeq_label::Key`); the suffix is always derived from the
// final segment so it matches the suffix used in the trait declaration.
func traitMethodSuffix(ifaceName string) string {
	name, crate := ifaceName, ""
	if idx := strings.LastIndex(name, "::"); idx != -1 {
		crate, _, _ = strings.Cut(name, "::")
		name = name[idx+2:]
	}
	name = strings.TrimPrefix(name, "r#")
	// An interface's trait that took another name, Display_ for Display,
	// keeps the suffix of its Go name, which its impls are written with.
	if goName, ok := renamedInterfaceTraitGoName(name, crate); ok {
		name = goName
	}
	suffix := strings.TrimPrefix(ToSnakeCase(name), "r#")
	if isRustPathKeyword(suffix) || isRustKeyword(suffix) {
		return suffix + "_"
	}
	return suffix
}

func localInterfaceMapKeyTypeName(ifaceName string) string {
	name := strings.TrimPrefix(ifaceName, "r#")
	// Display's trait Display_ keys its maps with GoDisplayInterfaceKey,
	// by its Go name, as its declaration does.
	if goName, ok := renamedInterfaceTraitGoName(name, ""); ok {
		name = goName
	}
	return "Go" + name + "InterfaceKey"
}

// interfaceTypeHasNamedEmbedded reports whether the given go/types interface
// embeds any other named interface that the transpiler emits as a Rust trait.
// Used to decide whether the implementation block must redeclare
// `__go_as_any` or inherit it from a supertrait.
func interfaceTypeHasNamedEmbedded(iface *types.Interface) bool {
	if iface == nil {
		return false
	}
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		named, ok := types.Unalias(iface.EmbeddedType(i)).(*types.Named)
		if !ok {
			continue
		}
		if _, ok := named.Underlying().(*types.Interface); !ok {
			continue
		}
		if _, ok := transpiledNamedInterfaceTypeNameFromTypes(named); ok {
			return true
		}
	}
	return false
}

func interfaceTypeExplicitlyEmbedsNamed(iface *types.Interface, target *types.Named) bool {
	if iface == nil || target == nil {
		return false
	}
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		named, ok := types.Unalias(iface.EmbeddedType(i)).(*types.Named)
		if !ok {
			continue
		}
		if types.Identical(named, target) {
			return true
		}
		embedded, ok := named.Underlying().(*types.Interface)
		if ok && interfaceTypeExplicitlyEmbedsNamed(embedded, target) {
			return true
		}
	}
	return false
}

func goTypeParamConstraintToRust(t types.Type) (string, bool) {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return "", false
	}
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	if !ok {
		return "", false
	}
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		switch embedded := types.Unalias(iface.EmbeddedType(i)).(type) {
		case *types.Union:
			if embedded.Len() == 0 {
				continue
			}
			return goTypesTypeToRust(embedded.Term(0).Type()), true
		default:
			return goTypesTypeToRust(embedded), true
		}
	}
	return "", false
}

func typeParamConstraintLowersToRustString(t types.Type) bool {
	rustType, ok := goTypeParamConstraintToRust(t)
	return ok && rustType == "String"
}

func goTypeParamNameToRust(t types.Type) (string, bool) {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Obj() == nil {
		return "", false
	}
	return RustTypeNameForUse(tp.Obj().Name()), true
}

func goTypeParamTraitConstraintName(t types.Type) (string, bool) {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return "", false
	}
	named, ok := types.Unalias(tp.Constraint()).(*types.Named)
	if !ok || named.Obj() == nil {
		return "", false
	}
	iface, ok := named.Underlying().(*types.Interface)
	if !ok || iface.NumMethods() == 0 {
		return "", false
	}
	return goTypesNamedTypeToRust(named), true
}

func goTypeParamHasAnyConstraint(t types.Type) bool {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return false
	}
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	return ok && !iface.IsComparable() && iface.NumMethods() == 0 && iface.NumEmbeddeds() == 0
}

func goTypeParamHasComparableConstraint(t types.Type) bool {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return false
	}
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	return ok && iface.IsComparable() && iface.NumMethods() == 0 && iface.NumEmbeddeds() == 0
}

func goTypeParamHasStringByteSliceConstraint(t types.Type) bool {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return false
	}
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	if !ok {
		return false
	}
	hasString := false
	hasByteSlice := false
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		embedded := types.Unalias(iface.EmbeddedType(i))
		union, ok := embedded.(*types.Union)
		if !ok {
			return false
		}
		for j := 0; j < union.Len(); j++ {
			switch {
			case isGoStringType(union.Term(j).Type()):
				hasString = true
			case isGoByteSliceType(union.Term(j).Type()):
				hasByteSlice = true
			default:
				return false
			}
		}
	}
	return hasString && hasByteSlice
}

func goTypeParamHasStringConstraint(t types.Type) bool {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return false
	}
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	if !ok || iface.NumEmbeddeds() == 0 {
		return false
	}
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		if !constraintTermIsStringOnly(iface.EmbeddedType(i)) {
			return false
		}
	}
	return true
}

func constraintTermIsStringOnly(t types.Type) bool {
	t = types.Unalias(t)
	if union, ok := t.(*types.Union); ok {
		if union.Len() == 0 {
			return false
		}
		for i := 0; i < union.Len(); i++ {
			if !isGoStringType(union.Term(i).Type()) {
				return false
			}
		}
		return true
	}
	return isGoStringType(t)
}

func isGoStringType(t types.Type) bool {
	basic, ok := types.Unalias(t).Underlying().(*types.Basic)
	return ok && basic.Kind() == types.String
}

func isGoByteSliceType(t types.Type) bool {
	slice, ok := types.Unalias(t).Underlying().(*types.Slice)
	return ok && isByteType(slice.Elem())
}

func goTypeParamHasIntegerConstraint(t types.Type) bool {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return false
	}
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	if !ok {
		return false
	}
	hasTerm := false
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		embedded := types.Unalias(iface.EmbeddedType(i))
		if union, ok := embedded.(*types.Union); ok {
			for j := 0; j < union.Len(); j++ {
				if !isGoIntegerType(union.Term(j).Type()) {
					return false
				}
				hasTerm = true
			}
			continue
		}
		if !isGoIntegerType(embedded) {
			return false
		}
		hasTerm = true
	}
	return hasTerm
}

func goTypeParamOrderedTraitConstraintName(t types.Type) (string, bool) {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return "", false
	}
	named, ok := types.Unalias(tp.Constraint()).(*types.Named)
	if !ok || named.Obj() == nil {
		return "", false
	}
	if pkg := named.Obj().Pkg(); pkg != nil && isStdlibPackage(pkg.Path()) && !isSourceMappedPackagePath(pkg.Path()) {
		return "", false
	}
	iface, ok := named.Underlying().(*types.Interface)
	if !ok || !interfaceEmbedsOnlyOrderedTerms(iface) {
		return "", false
	}
	return goTypesNamedTypeToRust(named), true
}

func goTypeParamHasOrderedConstraint(t types.Type) bool {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return false
	}
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	return ok && interfaceEmbedsOnlyOrderedTerms(iface)
}

func typeExprIsOrderedTypeParam(expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || expr == nil {
		return false
	}
	typ := typeInfo.GetType(expr)
	if _, ok := types.Unalias(typ).(*types.TypeParam); !ok {
		return false
	}
	return goTypeParamHasOrderedConstraint(typ)
}

func interfaceEmbedsOnlyOrderedTerms(iface *types.Interface) bool {
	if iface == nil || iface.NumEmbeddeds() == 0 {
		return false
	}
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		if !constraintTermIsOrderedOnly(iface.EmbeddedType(i)) {
			return false
		}
	}
	return true
}

func constraintTermIsOrderedOnly(t types.Type) bool {
	if t == nil {
		return false
	}
	switch u := types.Unalias(t).(type) {
	case *types.Union:
		if u.Len() == 0 {
			return false
		}
		for i := 0; i < u.Len(); i++ {
			if !isGoOrderedType(u.Term(i).Type()) {
				return false
			}
		}
		return true
	default:
		if iface, ok := types.Unalias(t).Underlying().(*types.Interface); ok {
			return interfaceEmbedsOnlyOrderedTerms(iface)
		}
		return isGoOrderedType(t)
	}
}

func isGoOrderedType(t types.Type) bool {
	if t == nil {
		return false
	}
	basic, ok := types.Unalias(t).Underlying().(*types.Basic)
	if !ok {
		return false
	}
	info := basic.Info()
	return info&types.IsInteger != 0 || info&types.IsFloat != 0 || info&types.IsString != 0
}

func goTypeParamSliceConstraintToRust(t types.Type) (string, bool) {
	elem, ok := goTypeParamSliceConstraintElem(t)
	if !ok {
		return "", false
	}
	return "Vec<" + goTypesCollectionElemTypeToRust(elem) + ">", true
}

func goTypeParamSliceConstraintElem(t types.Type) (types.Type, bool) {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return nil, false
	}
	return constraintSliceElem(tp.Constraint())
}

func constraintSliceElem(t types.Type) (types.Type, bool) {
	if t == nil {
		return nil, false
	}
	switch u := types.Unalias(t).(type) {
	case *types.Union:
		var elem types.Type
		for i := 0; i < u.Len(); i++ {
			termElem, ok := constraintSliceElem(u.Term(i).Type())
			if !ok {
				return nil, false
			}
			if elem == nil {
				elem = termElem
				continue
			}
			if !types.Identical(types.Unalias(elem), types.Unalias(termElem)) {
				return nil, false
			}
		}
		if elem == nil {
			return nil, false
		}
		return elem, true
	case *types.Slice:
		return types.Unalias(u.Elem()), true
	default:
		if iface, ok := types.Unalias(t).Underlying().(*types.Interface); ok {
			var elem types.Type
			for i := 0; i < iface.NumEmbeddeds(); i++ {
				embeddedElem, ok := constraintSliceElem(iface.EmbeddedType(i))
				if !ok {
					return nil, false
				}
				if elem == nil {
					elem = embeddedElem
					continue
				}
				if !types.Identical(types.Unalias(elem), types.Unalias(embeddedElem)) {
					return nil, false
				}
			}
			if elem != nil {
				return elem, true
			}
		}
		return nil, false
	}
}

func goTypeParamHasPointerConstraint(t types.Type) bool {
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok || tp.Constraint() == nil {
		return false
	}
	return constraintEmbedsOnlyPointerTypes(tp.Constraint())
}

func constraintEmbedsOnlyPointerTypes(t types.Type) bool {
	if t == nil {
		return false
	}
	iface, ok := types.Unalias(t).Underlying().(*types.Interface)
	if !ok || iface.NumEmbeddeds() == 0 {
		return false
	}
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		if !constraintTermIsPointerOnly(iface.EmbeddedType(i)) {
			return false
		}
	}
	return true
}

func constraintTermIsPointerOnly(t types.Type) bool {
	if t == nil {
		return false
	}
	switch u := types.Unalias(t).(type) {
	case *types.Pointer:
		return true
	case *types.Union:
		if u.Len() == 0 {
			return false
		}
		for i := 0; i < u.Len(); i++ {
			if !constraintTermIsPointerOnly(u.Term(i).Type()) {
				return false
			}
		}
		return true
	default:
		if _, ok := types.Unalias(t).Underlying().(*types.Interface); ok {
			return constraintEmbedsOnlyPointerTypes(t)
		}
		return false
	}
}

func isGoIntegerType(t types.Type) bool {
	if t == nil {
		return false
	}
	basic, ok := types.Unalias(t).Underlying().(*types.Basic)
	return ok && basic.Info()&types.IsInteger != 0
}

func goTypeParamTraitConstraintNameFromExpr(expr ast.Expr) (string, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return "", false
	}
	typ := typeInfo.GetType(expr)
	if typ == nil {
		return "", false
	}
	return goTypeParamTraitConstraintName(typ)
}

// getStructSignature creates a unique signature for a struct type based on its fields
func getStructSignature(structType *ast.StructType) string {
	var sig strings.Builder
	sig.WriteString("struct{")
	for i, field := range structType.Fields.List {
		if i > 0 {
			sig.WriteString(";")
		}
		// Add field names
		for j, name := range field.Names {
			if j > 0 {
				sig.WriteString(",")
			}
			sig.WriteString(name.Name)
		}
		sig.WriteString(":")
		// Add field type - need to handle nested structs specially
		if nestedStruct, ok := field.Type.(*ast.StructType); ok {
			// For nested anonymous structs, include their full signature
			sig.WriteString(getStructSignature(nestedStruct))
		} else if typ := anonymousStructFieldType(field.Type); typ != nil {
			// The field's type, so that struct{ v *Node } and
			// struct{ v *int } are two Rust structs. The kind of syntax
			// node alone, *ast.StarExpr for both, made them one.
			sig.WriteString(types.TypeString(typ, nil))
		} else {
			sig.WriteString(types.ExprString(field.Type))
		}
	}
	sig.WriteString("}")
	return sig.String()
}

// anonymousStructGoTypes holds the Go type of each registered anonymous
// struct's syntax, so that two spellings of one type, such as
// struct{ f func(a int) } and struct{ f func(b int) }, are one Rust struct.
// It is keyed by syntax node: anonymousStructs, which names the nodes, is
// the current package's.
var anonymousStructGoTypes = map[*ast.StructType]types.Type{}

// anonymousStructNameForGoType is the current package's anonymous struct of
// a type identical to typ, in the order the structs were named.
func anonymousStructNameForGoType(typ types.Type) string {
	if typ == nil {
		return ""
	}
	best := ""
	for name, node := range anonymousStructs {
		registered, ok := anonymousStructGoTypes[node]
		if !ok || !types.Identical(typ, registered) {
			continue
		}
		if best == "" || len(name) < len(best) || (len(name) == len(best) && name < best) {
			best = name
		}
	}
	return best
}

// generateAnonymousStructType generates a unique type name for an anonymous struct
func generateAnonymousStructType(structType *ast.StructType) string {
	// Check if we've already generated a type for this struct signature
	sig := getStructSignature(structType)
	goType := anonymousStructFieldType(structType)
	// An unnamed struct type that a package-level alias names, type pos =
	// struct{ x, y int }, is the alias's struct wherever it is spelled out,
	// as a parameter's struct{ x, y int } is: an alias is the type itself
	// (#332).
	if st, ok := types.Unalias(goType).(*types.Struct); ok && goType != nil {
		if aliasName := packageStructAliasName(st); aliasName != "" {
			return aliasName
		}
	}
	if typeName := anonymousStructNameForGoType(goType); typeName != "" {
		anonymousStructTypeMap[sig] = typeName
	}
	if typeName, exists := anonymousStructTypeMap[sig]; exists {
		if _, registered := structDefs[typeName]; !registered {
			registerStructDef(typeName, structType)
		}
		if anonymousStructModuleNames == nil {
			anonymousStructModuleNames = make(map[string]string)
		}
		if anonymousStructModuleNames[typeName] == "" {
			if ctx := GetTranspileContext(); ctx != nil && ctx.CurrentModuleName != "" {
				anonymousStructModuleNames[typeName] = ctx.CurrentModuleName
			}
		}
		return typeName
	}

	// Generate a new type name for this struct
	anonymousStructCounter++
	typeName := fmt.Sprintf("AnonymousStruct%d", anonymousStructCounter)
	anonymousStructs[typeName] = structType
	anonymousStructTypeMap[sig] = typeName
	if goType != nil {
		anonymousStructGoTypes[structType] = goType
	}
	if anonymousStructModuleNames == nil {
		anonymousStructModuleNames = make(map[string]string)
	}
	if ctx := GetTranspileContext(); ctx != nil && ctx.CurrentModuleName != "" {
		anonymousStructModuleNames[typeName] = ctx.CurrentModuleName
	}
	registerStructDef(typeName, structType)

	// Process nested structs in fields to ensure they're also generated
	for _, field := range structType.Fields.List {
		if nestedStruct, ok := field.Type.(*ast.StructType); ok {
			// Recursively generate type for nested struct
			generateAnonymousStructType(nestedStruct)
		}
	}

	return typeName
}

func anonymousStructFieldType(expr ast.Expr) types.Type {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return nil
	}
	return typeInfo.GetType(expr)
}

// lookupAnonymousStructName finds the anonymous struct name for a *types.Struct:
// the registered anonymous struct of the identical type, or else the first,
// by name, whose field names match.
func lookupAnonymousStructName(structType *types.Struct) string {
	names := make([]string, 0, len(anonymousStructs))
	for anonName := range anonymousStructs {
		names = append(names, anonName)
	}
	sort.Slice(names, func(i, j int) bool {
		if len(names[i]) != len(names[j]) {
			return len(names[i]) < len(names[j])
		}
		return names[i] < names[j]
	})
	if anonName := anonymousStructNameForGoType(structType); anonName != "" {
		return anonName
	}
	for _, anonName := range names {
		if typ := anonymousStructFieldType(anonymousStructs[anonName]); typ != nil && types.Identical(typ, structType) {
			return anonName
		}
	}
	numFields := structType.NumFields()
	for _, anonName := range names {
		anonAST := anonymousStructs[anonName]
		// Count AST fields (expand grouped names)
		astFieldCount := 0
		for _, field := range anonAST.Fields.List {
			if len(field.Names) == 0 {
				astFieldCount++ // embedded field
			} else {
				astFieldCount += len(field.Names)
			}
		}
		if astFieldCount != numFields {
			continue
		}
		// Compare field names in order
		match := true
		idx := 0
		for _, field := range anonAST.Fields.List {
			if len(field.Names) == 0 {
				if idx >= numFields || structType.Field(idx).Name() != getEmbeddedFieldName(field.Type) {
					match = false
					break
				}
				idx++
				continue
			}
			for _, name := range field.Names {
				if idx >= numFields || structType.Field(idx).Name() != name.Name {
					match = false
					break
				}
				idx++
			}
			if !match {
				break
			}
		}
		if match && idx == numFields {
			return anonName
		}
	}
	return ""
}

// GoTypeToRustParam generates Rust type for function parameters
// Interface parameters are not wrapped to avoid trait object issues
func GoTypeToRustParam(expr ast.Expr) string {
	if interfaceName, ok := transpiledNamedInterfaceTypeNameFromExpr(expr); ok {
		return rustLocalInterfaceParam(interfaceName)
	}
	if typ, ok := typeInfoTypeForTypeExpr(expr); ok {
		if rustType, ok := goTypesNamedFunctionTypeToRust(typ); ok {
			return rustType
		}
	}
	if typeExprIsOrderedTypeParam(expr) {
		return goTypeToRustBase(expr)
	}

	// For non-interface types, use regular wrapping
	return GoTypeToRust(expr)
}

func GoTypeToRust(expr ast.Expr) string {
	if typ, ok := typeInfoTypeForTypeExpr(expr); ok {
		if rustType, ok := goTypesNamedFunctionTypeToRust(typ); ok {
			return rustType
		}
		if rustType, ok := goTypeParamSliceConstraintToRust(typ); ok {
			return goTypesWrappedRustType(rustType)
		}
	}

	baseType := goTypeToRustBase(expr)

	// Determine wrapper types based on concurrency needs
	outerWrapper := GetOuterWrapperType()
	innerWrapper := GetInnerWrapperType()

	trackWrapperImports()

	// Special case for error type - it's already Option
	if ident, ok := expr.(*ast.Ident); ok && ident.Name == "error" {
		return outerWrapper + "<" + innerWrapper + "<" + baseType + ">>"
	}

	// Check if this is a type alias - type aliases are already fully typed
	if ident, ok := expr.(*ast.Ident); ok {
		// A struct type declared in a function is held in a cell as a
		// field of an anonymous struct written at the top of the crate,
		// as the field of another type is.
		if _, local := topLevelFunctionLocalStructName(ident); IsTypeAlias(ident.Name) && !local && !isPackageStructAliasIdent(ident) {
			// Type alias - already includes wrapper
			return baseType
		}
	}

	// Channel types are not wrapped - GoChannel is already a shared, cloneable type
	if _, isChan := expr.(*ast.ChanType); isChan {
		return baseType
	}
	// Nor is an alias of one from another package, producer.Stream for
	// type Stream = <-chan int, which a local alias's IsTypeAlias covers.
	if typ, ok := typeInfoTypeForTypeExpr(expr); ok {
		if isBareDefinedChannelType(typ) {
			return baseType
		}
		if _, isAlias := typ.(*types.Alias); isAlias {
			if _, isChan := types.Unalias(typ).(*types.Chan); isChan {
				return baseType
			}
		}
	}

	// Bare sync helper types handle synchronization internally. Other sync
	// package values, such as sync.Map, still use normal Go field handles.
	if isSyncParam(expr) {
		return baseType
	}

	// Wrap everything in appropriate wrapper
	// Don't double-wrap pointers - they're already wrapped
	if _, isPointer := expr.(*ast.StarExpr); !isPointer {
		return outerWrapper + "<" + innerWrapper + "<Option<" + baseType + ">>>"
	}

	return baseType
}

// isPackageStructAliasIdent reports whether ident names a package-level
// alias of an unnamed struct type, type Polar = struct{ R, Theta float64 },
// which is written as a struct of its own name: a value of it is held in a
// cell, as a value of a defined struct type is, not bare as the Rust type
// alias another alias is written as.
func isPackageStructAliasIdent(ident *ast.Ident) bool {
	if ident == nil || IsBareStructAlias(ident.Name) {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	typeName, ok := typeInfo.info.Uses[ident].(*types.TypeName)
	if !ok {
		typeName, ok = typeInfo.info.Defs[ident].(*types.TypeName)
	}
	if !ok || !typeName.IsAlias() || typeName.Pkg() == nil || typeName.Parent() != typeName.Pkg().Scope() {
		return false
	}
	st, ok := types.Unalias(typeName.Type()).(*types.Struct)
	if !ok {
		return false
	}
	return packageStructAliasGoName(typeName.Pkg(), st) == ident.Name
}

func pointerAliasElemTypeToRust(star *ast.StarExpr) (string, bool) {
	if star == nil || isFunctionSignatureTypeExpr(star.X) {
		return "", false
	}
	typ, ok := typeInfoTypeForTypeExpr(star)
	if !ok {
		return "", false
	}
	ptr, ok := types.Unalias(typ).Underlying().(*types.Pointer)
	if !ok {
		return "", false
	}
	alias, ok := ptr.Elem().(*types.Alias)
	if !ok {
		return "", false
	}
	return goTypesTypeToRust(types.Unalias(alias)), true
}

func pointerTypeExprElemIsGoError(star *ast.StarExpr) bool {
	typ, ok := typeInfoTypeForTypeExpr(star)
	if !ok {
		return false
	}
	ptr, ok := types.Unalias(typ).Underlying().(*types.Pointer)
	return ok && isGoErrorType(ptr.Elem())
}

func rustGoErrorHandleType() string {
	trackWrapperImports()
	return GetOuterWrapperType() + "<" + GetInnerWrapperType() + "<Option<" + rustErrorPayloadType() + ">>>"
}

// Generate Rust closure type from Go function type
func generateClosureType(funcType *ast.FuncType) string {
	var paramTypes []string
	if funcType.Params != nil {
		for _, field := range funcType.Params.List {
			paramType := GoTypeToRustParam(field.Type)
			// Add one param type for each name (or one if no names)
			count := len(field.Names)
			if count == 0 {
				count = 1
			}
			for i := 0; i < count; i++ {
				paramTypes = append(paramTypes, paramType)
			}
		}
	}

	// Determine return type
	var returnType string
	if funcType.Results == nil || len(funcType.Results.List) == 0 {
		returnType = "()"
	} else if len(funcType.Results.List) == 1 && len(funcType.Results.List[0].Names) == 0 {
		// Single unnamed return
		returnType = GoReturnTypeToRust(funcType.Results.List[0].Type)
	} else {
		// Multiple returns or named returns
		var retTypes []string
		for _, field := range funcType.Results.List {
			retType := GoReturnTypeToRust(field.Type)
			count := len(field.Names)
			if count == 0 {
				count = 1
			}
			for i := 0; i < count; i++ {
				retTypes = append(retTypes, retType)
			}
		}
		returnType = "(" + strings.Join(retTypes, ", ") + ")"
	}

	// Build the closure type
	paramsStr := strings.Join(paramTypes, ", ")
	return funcValueRustType(paramsStr, returnType)
}

func fixedArrayLengthFromTypeInfo(arrayType *ast.ArrayType) (int64, bool) {
	if arrayType == nil || arrayType.Len == nil {
		return 0, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return 0, false
	}
	if tv, ok := typeInfo.info.Types[arrayType.Len]; ok && tv.Value != nil {
		if n, exact := constant.Int64Val(tv.Value); exact && n >= 0 {
			return n, true
		}
	}
	if tv, ok := typeInfo.info.Types[arrayType]; ok && tv.Type != nil {
		if array, ok := types.Unalias(tv.Type).Underlying().(*types.Array); ok {
			return array.Len(), true
		}
	}
	return 0, false
}

// topLevelFunctionLocalStructName is the anonymous struct a struct type
// declared in a function is written as, when ident names one while
// writeAnonymousStructDefinitions writes at the top of the crate: the
// type's own name is an alias only inside its function.
func topLevelFunctionLocalStructName(ident *ast.Ident) (string, bool) {
	if !writingTopLevelAnonymousStructs || !isFunctionLocalStructTypeName(ident) {
		return "", false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return "", false
	}
	named, ok := types.Unalias(typeInfo.GetType(ident)).(*types.Named)
	if !ok {
		return "", false
	}
	anonymous, local := functionLocalStructRustType(named)
	return anonymous, local && anonymous != ""
}

func goTypeToRustBase(expr ast.Expr) string {
	// type Empty interface{}, of this package or another, holds what any
	// does, a boxed Any.
	if isNamedEmptyInterfaceTypeExpr(expr) {
		return rustAnyTraitObject()
	}
	switch t := expr.(type) {
	case *ast.Ident:
		switch t.Name {
		case "string":
			return "String"
		case "int":
			return rustIntType()
		case "int8":
			return "i8"
		case "int16":
			return "i16"
		case "int32", "rune":
			return "i32"
		case "int64":
			return "i64"
		case "uint":
			return rustUintType()
		case "uint8", "byte":
			return "u8"
		case "uint16":
			return "u16"
		case "uint32":
			return "u32"
		case "uint64":
			return "u64"
		case "uintptr":
			return "usize"
		case "float32":
			return "f32"
		case "float64":
			return "f64"
		case "complex64":
			TrackImport("num::Complex")
			return "num::Complex<f32>"
		case "complex128":
			TrackImport("num::Complex")
			return "num::Complex<f64>"
		case "bool":
			return "bool"
		case "any":
			return rustAnyTraitObject()
		case "error":
			return "Option<" + rustErrorPayloadType() + ">"
		default:
			typeInfo := GetTypeInfo()
			if typeInfo != nil {
				typ := typeInfo.GetType(t)
				_, isAlias := typ.(*types.Alias)
				if !isAlias && isGoErrorType(typ) {
					return rustErrorPayloadType()
				}
				if rustType, ok := goTypeParamNameToRust(typ); ok {
					return rustType
				}
				if rustType, ok := goTypeParamConstraintToRust(typ); ok {
					return rustType
				}
			}
			if typeInfo != nil {
				if interfaceName, ok := localNamedInterfaceTypeNameFromTypes(typeInfo.GetType(t)); ok {
					return rustLocalInterfaceTraitObject(RustTypeNameForUse(interfaceName))
				}
			}
			if anonymous, ok := topLevelFunctionLocalStructName(t); ok {
				return anonymous
			}
			return RustTypeNameForUse(t.Name)
		}
	case *ast.InterfaceType:
		// Empty interface{} becomes Box<dyn Any>
		if len(t.Methods.List) == 0 {
			return rustAnyTraitObject()
		}
		if typeInfo := GetTypeInfo(); typeInfo != nil && isGoErrorType(typeInfo.GetType(t)) {
			return rustErrorPayloadType()
		}
		return "Unknown"
	case *ast.ArrayType:
		elemType := goCollectionElemTypeToRust(t.Elt)
		if t.Len != nil {
			// Fixed-size array
			if lit, ok := t.Len.(*ast.BasicLit); ok {
				return "[" + elemType + "; " + lit.Value + "]"
			}
			if length, ok := fixedArrayLengthFromTypeInfo(t); ok {
				return "[" + elemType + "; " + strconv.FormatInt(length, 10) + "]"
			}
		}
		// Slice
		return "Vec<" + elemType + ">"
	case *ast.MapType:
		TrackImport("BTreeMap")
		if typeInfo := GetTypeInfo(); typeInfo != nil {
			NoteMapValueType(typeInfo.GetType(t.Value))
		}
		keyType := goMapKeyTypeToRustBase(t.Key)
		valueType := GoTypeToRust(t.Value)
		return "BTreeMap<" + keyType + ", " + valueType + ">"
	case *ast.StarExpr:
		if pointerTypeExprElemIsGoError(t) {
			return rustGoErrorHandleType()
		}
		// Pointer to sync types → bare type (they handle sharing internally)
		if isSyncParam(t) {
			return goTypeToRustBase(t.X)
		}
		// Pointer type - wrap the base type (not already wrapped)
		innerType := goTypeToRustBase(t.X)
		if aliasElemType, ok := pointerAliasElemTypeToRust(t); ok {
			innerType = aliasElemType
		}
		outerWrapper := GetOuterWrapperType()
		innerWrapper := GetInnerWrapperType()
		return outerWrapper + "<" + innerWrapper + "<Option<" + innerType + ">>>"
	case *ast.FuncType:
		// Function type - generate a closure type
		return generateClosureType(t)
	case *ast.IndexExpr:
		typeInfo := GetTypeInfo()
		if typeInfo != nil {
			if typ := typeInfo.GetType(t); typ != nil {
				return goTypesTypeToRust(typ)
			}
		}
		if rustType, ok := goCallableTypeFromTypeInfo(t); ok {
			return rustType
		}
		outerWrapper := GetOuterWrapperType()
		innerWrapper := GetInnerWrapperType()
		return fmt.Sprintf("/* ERROR: Unsupported instantiated generic type */ %s<%s<Option<()>>>", outerWrapper, innerWrapper)
	case *ast.IndexListExpr:
		typeInfo := GetTypeInfo()
		if typeInfo != nil {
			if typ := typeInfo.GetType(t); typ != nil {
				return goTypesTypeToRust(typ)
			}
		}
		if rustType, ok := goCallableTypeFromTypeInfo(t); ok {
			return rustType
		}
		outerWrapper := GetOuterWrapperType()
		innerWrapper := GetInnerWrapperType()
		return fmt.Sprintf("/* ERROR: Unsupported instantiated generic type */ %s<%s<Option<()>>>", outerWrapper, innerWrapper)
	case *ast.ChanType:
		NeedGoChannel()
		elemType := channelElemTypeExprToRust(t.Value)
		return "GoChannel<" + elemType + ">"
	case *ast.SelectorExpr:
		// Package-qualified types like sync.WaitGroup, sync.Mutex
		if typeInfo := GetTypeInfo(); typeInfo != nil && isRuntimeErrorInterface(typeInfo.GetType(t)) {
			return rustErrorPayloadType()
		}
		if ident, ok := t.X.(*ast.Ident); ok {
			if ifaceName, ok := transpiledNamedInterfaceTypeNameFromExpr(t); ok {
				return rustLocalInterfaceTraitObject(ifaceName)
			}
			if isSourceMappedPackagePath(goPackageImports[ident.Name]) {
				if rustName, ok := rustTypeNameForImportedPackagePath(goPackageImports[ident.Name], t.Sel.Name); ok {
					return rustName
				}
			}
			if isSyncPackageIdent(ident) {
				switch t.Sel.Name {
				case "WaitGroup":
					NeedWaitGroup()
					return "WaitGroup"
				case "Mutex":
					NeedGoMutex()
					return "GoMutex"
				case "RWMutex":
					NeedGoRWMutex()
					return "GoRWMutex"
				case "Once":
					NeedGoOnce()
					return "GoOnce"
				case "Cond":
					NeedGoCond()
					return "GoCond"
				}
			}
			if ident.Name == "strings" && t.Sel.Name == "Builder" {
				return "String"
			}
			if ident.Name == "unsafe" && t.Sel.Name == "Pointer" {
				return "usize"
			}
			if ident.Name == "time" {
				switch t.Sel.Name {
				case "Time":
					NeedGoTime()
					return "GoTime"
				case "Duration":
					if named, ok := namedTypeForTypeExpr(t); ok {
						if rustType, ok := sourceMappedStdlibStubBackedNamedIntegerRustType(named); ok {
							return rustType
						}
					}
					return "std::time::Duration"
				case "Timer":
					return "GoTimer"
				case "Ticker":
					return "GoTicker"
				}
			}
			if ident.Name == "context" && t.Sel.Name == "Context" {
				NeedGoContext()
				return "GoContext"
			}
			if ident.Name == "context" && t.Sel.Name == "CancelFunc" {
				NeedGoContext()
				return "GoCancelFunc"
			}
			if ident.Name == "context" && t.Sel.Name == "CancelCauseFunc" {
				NeedGoContext()
				return "GoCancelCauseFunc"
			}
			if isStdlibPackage(goPackageImports[ident.Name]) {
				if named, ok := namedTypeForTypeExpr(t); ok {
					if ifaceName, ok := transpiledNamedInterfaceTypeNameFromTypes(named); ok {
						return rustLocalInterfaceTraitObject(ifaceName)
					}
					if sig, ok := signatureFromType(named); ok {
						return signatureToBoxDynFn(sig)
					}
				}
			}
			if named, ok := namedTypeForTypeExpr(t); ok {
				if ifaceName, ok := transpiledNamedInterfaceTypeNameFromTypes(named); ok {
					return rustLocalInterfaceTraitObject(ifaceName)
				}
			}
			if rustName, ok := rustTypeNameForImportedPackagePath(goPackageImports[ident.Name], t.Sel.Name); ok {
				return rustName
			}
		}
		if ident, ok := t.X.(*ast.Ident); ok {
			rustName := fmt.Sprintf("%s_%s", ident.Name, t.Sel.Name)
			pkgPath := goPackageImports[ident.Name]
			if pkgPath == "" {
				if fallback, ok := fallbackStdlibPackagePathForImportName(ident.Name); ok {
					pkgPath = fallback
				}
			}
			if isStubBackedStdlibPackagePath(pkgPath) {
				RegisterExternalTypeStubForTypeExpr(t, rustName)
				if externalTypeExprFallbackIsInterface(pkgPath, t.Sel.Name) {
					RegisterExternalTypeStubInterface(rustName)
				} else {
					RegisterExternalTypeStub(rustName)
				}
			}
			return rustName
		}
		return fmt.Sprintf("%T_%s", t.X, t.Sel.Name)
	case *ast.Ellipsis:
		// Variadic parameter ...T is treated as []T (slice) in Go
		elemType := goCollectionElemTypeToRust(t.Elt)
		return "Vec<" + elemType + ">"
	case *ast.StructType:
		// Anonymous struct type - generate a unique type name
		return generateAnonymousStructType(t)
	case *ast.ParenExpr:
		// type twin (pair) is type twin pair (#574).
		return goTypeToRustBase(t.X)
	default:
		// Unhandled type
		outerWrapper := GetOuterWrapperType()
		innerWrapper := GetInnerWrapperType()
		return fmt.Sprintf("/* TODO: Unhandled type */ %s<%s<Option<()>>>", outerWrapper, innerWrapper)
	}
}

func goMapKeyTypeToRustBase(expr ast.Expr) string {
	if typeInfo := GetTypeInfo(); typeInfo != nil {
		if typ := typeInfo.GetType(expr); typ != nil {
			return goTypesMapKeyToRust(typ)
		}
	}
	if star, ok := expr.(*ast.StarExpr); ok {
		keyHelper := "GoLocalPtrKey"
		if typeInfo := GetTypeInfo(); typeInfo != nil {
			if typ := typeInfo.GetType(expr); typ != nil {
				keyHelper = goPtrKeyHelperNameForType(typ)
			} else {
				NeedGoPtrKey()
			}
		} else {
			NeedGoPtrKey()
		}
		return keyHelper + "<" + goTypeToRustBase(star.X) + ">"
	}
	// Interface-typed map keys: trait objects don't impl Ord/Borrow, so wrap
	// them in GoLocalPtrKey for identity-based comparison (matches Go's
	// interface equality semantics for pointer-backed interface keys).
	if typeInfo := GetTypeInfo(); typeInfo != nil {
		if ifaceName, ok := localNamedInterfaceTypeNameFromTypes(typeInfo.GetType(expr)); ok {
			return localInterfaceMapKeyTypeName(RustTypeNameForUse(ifaceName))
		}
		if ifaceName, ok := transpiledNamedInterfaceTypeNameFromExpr(expr); ok {
			NeedGoPtrKey()
			return "GoLocalPtrKey<" + rustLocalInterfaceTraitObject(ifaceName) + ">"
		}
	}
	if isEmptyInterfaceExpr(expr) {
		// map[any]V keys by the value the interface holds (#440).
		NeedGoAnyKey()
		return "GoAnyKey"
	}
	if typeInfo := GetTypeInfo(); typeInfo != nil {
		if typ := typeInfo.GetType(expr); isFloatMapKeyType(typ) {
			return floatMapKeyRustType(typ)
		}
	}
	return goTypeToRustBase(expr)
}

func isStdlibStubBackedType(t types.Type) bool {
	t = types.Unalias(t)
	switch typ := t.(type) {
	case *types.Named:
		return typ.Obj() != nil && typ.Obj().Pkg() != nil && isStubBackedStdlibPackagePath(typ.Obj().Pkg().Path())
	case *types.Pointer:
		return isStdlibStubBackedType(typ.Elem())
	default:
		return false
	}
}

func goPtrKeyHelperNameForType(t types.Type) string {
	if ptr, ok := types.Unalias(t).Underlying().(*types.Pointer); ok && isStdlibStubBackedType(ptr.Elem()) &&
		currentContext != nil && currentContext.UsePackageExternalStubs {
		return "GoPtrKey"
	}
	NeedGoPtrKey()
	return "GoLocalPtrKey"
}

func goCallableTypeFromTypeInfo(expr ast.Expr) (string, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return "", false
	}
	typ := typeInfo.GetType(expr)
	if typ == nil {
		return "", false
	}
	sig, ok := signatureFromType(typ)
	if !ok {
		return "", false
	}
	return signatureToBoxDynFn(sig), true
}

// zeroValueForGoType returns the Rust zero value for a Go type expression
func zeroValueForGoType(expr ast.Expr) string {
	switch t := expr.(type) {
	case *ast.Ident:
		switch t.Name {
		case "string":
			return "String::new()"
		case "int", "int8", "int16", "int32", "int64", "rune":
			return "0"
		case "uint", "uint8", "uint16", "uint32", "uint64", "uintptr", "byte":
			return "0"
		case "float32", "float64":
			return "0.0"
		case "bool":
			return "false"
		case "error":
			return rustEmptyErrorHandleValue()
		default:
			return "Default::default()"
		}
	case *ast.SelectorExpr:
		if ident, ok := t.X.(*ast.Ident); ok {
			if ident.Name == "strings" && t.Sel.Name == "Builder" && !isSourceMappedPackagePath(goPackageImports[ident.Name]) {
				return "String::new()"
			}
		}
		return "Default::default()"
	case *ast.ArrayType:
		if t.Len != nil {
			if typeInfo := GetTypeInfo(); typeInfo != nil {
				if array, ok := types.Unalias(typeInfo.GetType(t)).(*types.Array); ok {
					if isUnnamedMapType(array.Elem()) || isEmptyInterfaceType(array.Elem()) {
						return arrayZeroValueFromFn(array.Len(), array.Elem(), collectionElementZeroValue(array.Elem()))
					}
					return arrayZeroValueFromFn(array.Len(), array.Elem(), zeroValueForGoType(t.Elt))
				}
			}
			return "std::array::from_fn(|_| " + zeroValueForGoType(t.Elt) + ")"
		}
		return bareSliceZeroValue()
	case *ast.MapType:
		TrackImport("BTreeMap")
		return "BTreeMap::new()"
	default:
		return "Default::default()"
	}
}

func isDirectTypeParamType(typ types.Type) bool {
	if typ == nil {
		return false
	}
	_, ok := types.Unalias(typ).(*types.TypeParam)
	return ok
}

func writeDirectTypeParamWrappedZeroValue(out *strings.Builder, typeExpr ast.Expr, operation string) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(typeExpr)
	if typ == nil {
		out.WriteString("/* ERROR: Type information required for ")
		out.WriteString(operation)
		out.WriteString(" */ unimplemented!(\"type info required for ")
		out.WriteString(operation)
		out.WriteString("\")")
		return true
	}
	if !isDirectTypeParamType(typ) {
		return false
	}
	WriteWrappedNone(out)
	return true
}

func zeroValueForTypesType(typ types.Type) string {
	if typ == nil {
		return "Default::default()"
	}
	if isGoErrorType(typ) {
		return rustEmptyErrorHandleValue()
	}
	if named, ok := types.Unalias(typ).(*types.Named); ok {
		if zeroValue, ok := zeroValueForNamedOverNamedArray(named); ok {
			return zeroValue
		}
		if zeroValue, ok := zeroValueForNamedOverNamedScalar(named); ok {
			return zeroValue
		}
		if timeDurationUsesStdTimeDuration(named) {
			return "std::time::Duration::from_nanos(0)"
		}
		if _, isSlice := types.Unalias(named.Underlying()).(*types.Slice); isSlice {
			return "Default::default()"
		}
		if _, isMap := types.Unalias(named.Underlying()).(*types.Map); isMap {
			// The zero value of a defined map type is a nil map, as Go's
			// m == nil says: len and reads see no entries, and a write panics.
			var out strings.Builder
			out.WriteString(goTypesNamedTypeToRust(named))
			out.WriteString("(")
			WriteWrappedNone(&out)
			out.WriteString(")")
			return out.String()
		}
		if array, isArray := types.Unalias(named.Underlying()).(*types.Array); isArray {
			var out strings.Builder
			out.WriteString(goTypesNamedTypeToRust(named))
			out.WriteString("(")
			WriteWrapperPrefix(&out)
			out.WriteString("std::array::from_fn(|_| ")
			out.WriteString(collectionElementZeroValue(array.Elem()))
			out.WriteString(")")
			WriteWrapperSuffix(&out)
			out.WriteString(")")
			return out.String()
		}
		if basic, ok := types.Unalias(named.Underlying()).(*types.Basic); ok {
			zeroValue := zeroValueForBasicType(basic)
			if zeroValue != "" {
				rustType := goTypesNamedTypeToRust(named)
				if _, isExternalInteger := externalIntegerRustTypeForNamed(named); isExternalInteger {
					return rustType + "(" + zeroValue + ")"
				}
				var out strings.Builder
				out.WriteString(rustType)
				out.WriteString("(")
				WriteWrapperPrefix(&out)
				out.WriteString(zeroValue)
				WriteWrapperSuffix(&out)
				out.WriteString(")")
				return out.String()
			}
		}
	}
	switch t := typ.Underlying().(type) {
	case *types.Basic:
		if zeroValue := zeroValueForBasicType(t); zeroValue != "" {
			return zeroValue
		}
		return "Default::default()"
	case *types.Slice:
		return bareSliceZeroValue()
	case *types.Array:
		return arrayZeroValueFromFn(t.Len(), t.Elem(), collectionElementZeroValue(t.Elem()))
	case *types.Map:
		TrackImport("BTreeMap")
		return "BTreeMap::new()"
	case *types.Pointer:
		if helper, ok := bareSyncPointerHelper(typ); ok {
			return bareSyncPointerNil(helper)
		}
		trackWrapperImports()
		return GetOuterWrapperType() + "::new(" + GetInnerWrapperType() + "::new(None))"
	default:
		return "Default::default()"
	}
}

func zeroValueForNamedOverNamedArray(named *types.Named) (string, bool) {
	return zeroValueForNamedOverNamedUnderlying(named, func(underlyingNamed *types.Named) bool {
		_, ok := types.Unalias(underlyingNamed.Underlying()).(*types.Array)
		return ok
	})
}

func zeroValueForNamedOverNamedScalar(named *types.Named) (string, bool) {
	return zeroValueForNamedOverNamedUnderlying(named, func(underlyingNamed *types.Named) bool {
		_, ok := types.Unalias(underlyingNamed.Underlying()).(*types.Basic)
		return ok
	})
}

func zeroValueForNamedOverNamedUnderlying(named *types.Named, accepts func(*types.Named) bool) (string, bool) {
	if named == nil || named.Obj() == nil {
		return "", false
	}
	underlyingType, ok := LookupTypeDefinitionUnderlyingType(named.Obj().Name())
	if !ok || underlyingType == nil || types.Identical(named, underlyingType) {
		return "", false
	}
	underlyingNamed, ok := types.Unalias(underlyingType).(*types.Named)
	if !ok {
		return "", false
	}
	if accepts == nil || !accepts(underlyingNamed) {
		return "", false
	}
	var out strings.Builder
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(")
	WriteWrapperPrefix(&out)
	out.WriteString(zeroValueForTypesType(underlyingType))
	WriteWrapperSuffix(&out)
	out.WriteString(")")
	return out.String(), true
}

func zeroValueForBasicType(t *types.Basic) string {
	if t == nil {
		return ""
	}
	switch t.Kind() {
	case types.String:
		return "String::new()"
	case types.Bool:
		return "false"
	case types.Float32, types.Float64:
		return "0.0"
	case types.Int, types.Int8, types.Int16, types.Int32, types.Int64,
		types.Uint, types.Uint8, types.Uint16, types.Uint32, types.Uint64, types.Uintptr,
		types.UnsafePointer:
		return "0"
	default:
		return ""
	}
}

// isSyncPackageIdent reports whether ident, the package of a qualified type
// name, names the sync package, imported under any name: s.Mutex with sync
// imported as s is sync.Mutex (#398). go/types decides it: the ident's
// object is the package name it uses.
func isSyncPackageIdent(ident *ast.Ident) bool {
	typeInfo := GetTypeInfo()
	if ident == nil || typeInfo == nil || typeInfo.info == nil {
		return false
	}
	pkgName, ok := typeInfo.info.Uses[ident].(*types.PkgName)
	return ok && pkgName.Imported() != nil && pkgName.Imported().Path() == "sync"
}

// isSyncParam checks if a type expression is sync.WaitGroup, sync.Mutex,
// sync.Once, or pointers to them.
func isSyncParam(expr ast.Expr) bool {
	if star, ok := expr.(*ast.StarExpr); ok {
		return isSyncParam(star.X)
	}
	if sel, ok := expr.(*ast.SelectorExpr); ok {
		if ident, ok := sel.X.(*ast.Ident); ok && isSyncPackageIdent(ident) {
			return isBareSyncTypeName(sel.Sel.Name)
		}
	}
	return false
}

func isSourceMappedSyncParam(expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(expr)
	if ptr, ok := types.Unalias(typ).(*types.Pointer); ok {
		typ = ptr.Elem()
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return false
	}
	return named.Obj().Pkg().Path() == "sync" &&
		isSourceMappedPackagePath(named.Obj().Pkg().Path()) &&
		isBareSyncTypeName(named.Obj().Name())
}

func goCollectionElemTypeToRust(expr ast.Expr) string {
	if isFunctionSignatureTypeExpr(expr) {
		return GoTypeToRust(expr)
	}
	if ident, ok := expr.(*ast.Ident); ok && ident.Name == "error" {
		return GoTypeToRust(expr)
	}
	typeInfo := GetTypeInfo()
	var typ types.Type
	if typeInfo != nil {
		typ = typeInfo.GetType(expr)
		if goTypeParamHasOrderedConstraint(typ) {
			return goTypeToRustBase(expr)
		}
		if _, ok := types.Unalias(typ).(*types.TypeParam); ok {
			return GoTypeToRust(expr)
		}
		// A map is a reference: an element of an unnamed map type is the
		// map's handle, as a map value and a struct field of map type
		// are, so the element and every copy of it share the map (#318).
		// A defined map type is a newtype over the handle already.
		if _, ok := types.Unalias(typ).(*types.Map); ok {
			return GoTypeToRust(expr)
		}
	}
	if _, ok := expr.(*ast.MapType); ok && typ == nil {
		// Whether the element is the map's handle is decided from its type;
		// a missing type is a loader bug, so the element type does not
		// build rather than guess the representation.
		return "/* ERROR: type info required for a map element */ GoTypeInfoRequiredForMapElement"
	}
	if _, ok := goTypeParamTraitConstraintNameFromExpr(expr); ok {
		return GoTypeToRust(expr)
	}
	// Local named interfaces need wrapped slice elements: Box<dyn Trait> has no
	// Default (so make([]Trait, n) breaks) and can't be nil (so
	// interface-typed slice elements can't represent Go's nil interface value).
	// Wrapping mirrors the handling of `error` above.
	if _, ok := transpiledNamedInterfaceTypeNameFromExpr(expr); ok {
		return GoTypeToRust(expr)
	}
	return goTypeToRustBase(expr)
}

func typeExprIsAliasToStubBackedExternalInterface(expr ast.Expr) bool {
	ident, ok := expr.(*ast.Ident)
	if !ok || !IsTypeAlias(ident.Name) {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	named, ok := types.Unalias(typeInfo.GetType(ident)).(*types.Named)
	return ok && externalNamedIsInterface(named)
}

func isBareSyncTypeName(name string) bool {
	return name == "WaitGroup" || name == "Mutex" || name == "RWMutex" || name == "Once" || name == "Cond"
}

func isGoSyncNamedType(typ types.Type) bool {
	named, ok := typ.(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return false
	}
	return named.Obj().Pkg().Path() == "sync" && isBareSyncTypeName(named.Obj().Name())
}

func isSourceMappedGoSyncNamedType(typ types.Type) bool {
	if typ == nil {
		return false
	}
	if ptr, ok := types.Unalias(typ).(*types.Pointer); ok {
		typ = ptr.Elem()
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return false
	}
	return named.Obj().Pkg().Path() == "sync" &&
		isBareSyncTypeName(named.Obj().Name()) &&
		isSourceMappedPackagePath(named.Obj().Pkg().Path())
}

func isGoSyncOnceNamedType(typ types.Type) bool {
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return false
	}
	return named.Obj().Pkg().Path() == "sync" && named.Obj().Name() == "Once"
}

// goTypesTypeToRust converts a go/types.Type to the base Rust type string (unwrapped)
func goTypesTypeToRust(t types.Type) string {
	_, isAlias := t.(*types.Alias)
	if isAlias {
		// An alias of a program's defined type is that type: an alias of a
		// defined scalar is its newtype, not the scalar's basic type (#475).
		if named, ok := types.Unalias(t).(*types.Named); ok && named.Obj() != nil && named.Obj().Pkg() != nil {
			return goTypesTypeToRust(named)
		}
	}
	if !isAlias && isGoErrorType(t) {
		return rustErrorPayloadType()
	}
	if rustType, ok := goTypeParamNameToRust(t); ok {
		return rustType
	}
	if rustType, ok := goTypeParamConstraintToRust(t); ok {
		return rustType
	}
	if rustType, ok := goTypesKnownStdlibNamedTypeToRust(t); ok {
		return rustType
	}
	if interfaceName, ok := transpiledNamedInterfaceTypeNameFromTypes(t); ok {
		return rustLocalInterfaceTraitObject(interfaceName)
	}
	if sig, ok := signatureFromType(t); ok {
		return signatureToBoxDynFn(sig)
	}
	if named, ok := types.Unalias(t).(*types.Named); ok && named.Obj() != nil && named.Obj().Pkg() != nil && isStdlibPackage(named.Obj().Pkg().Path()) {
		return goTypesNamedTypeToRust(named)
	}
	if named, ok := t.(*types.Named); ok && named.Obj() != nil {
		obj := named.Obj()
		if obj.Pkg() == nil && obj.Name() == "error" {
			return rustErrorPayloadType()
		}
		if obj.Pkg() != nil && isStdlibPackage(obj.Pkg().Path()) {
			return goTypesNamedTypeToRust(named)
		}
		if _, isBasic := types.Unalias(named.Underlying()).(*types.Basic); isBasic {
			return goTypesNamedTypeToRust(named)
		}
		if _, isSlice := types.Unalias(named.Underlying()).(*types.Slice); isSlice {
			return goTypesNamedTypeToRust(named)
		}
		if _, isMap := types.Unalias(named.Underlying()).(*types.Map); isMap {
			return goTypesNamedTypeToRust(named)
		}
		// A defined array type is a newtype over the array's cell, as its
		// literals and declarations write it.
		if _, isArray := types.Unalias(named.Underlying()).(*types.Array); isArray {
			return goTypesNamedTypeToRust(named)
		}
	}
	switch ut := t.Underlying().(type) {
	case *types.Basic:
		switch ut.Kind() {
		case types.String:
			return "String"
		case types.UntypedString:
			return "String"
		case types.Int:
			return rustIntType()
		case types.UntypedInt:
			return rustIntType()
		case types.UntypedRune:
			return "i32"
		case types.Int8:
			return "i8"
		case types.Int16:
			return "i16"
		case types.Int32:
			return "i32"
		case types.Int64:
			return "i64"
		case types.Uint:
			return rustUintType()
		case types.Uint8:
			return "u8"
		case types.Uint16:
			return "u16"
		case types.Uint32:
			return "u32"
		case types.Uint64:
			return "u64"
		case types.Uintptr:
			return "usize"
		case types.UnsafePointer:
			return "usize"
		case types.Float32:
			return "f32"
		case types.Float64:
			return "f64"
		case types.UntypedFloat:
			return "f64"
		case types.Complex64:
			TrackImport("num::Complex")
			return "num::Complex<f32>"
		case types.Complex128:
			TrackImport("num::Complex")
			return "num::Complex<f64>"
		case types.UntypedComplex:
			TrackImport("num::Complex")
			return "num::Complex<f64>"
		case types.Bool:
			return "bool"
		case types.UntypedBool:
			return "bool"
		default:
			return fmt.Sprintf("/* unknown basic type: %s */", ut.Name())
		}
	case *types.Slice:
		return "Vec<" + goTypesCollectionElemTypeToRust(ut.Elem()) + ">"
	case *types.Array:
		return "[" + goTypesCollectionElemTypeToRust(ut.Elem()) + "; " + strconv.FormatInt(ut.Len(), 10) + "]"
	case *types.Pointer:
		if isGoErrorType(ut.Elem()) {
			return rustGoErrorHandleType()
		}
		// A pointer to one of sync's types is the helper itself.
		if bareSyncPointerType(t) {
			return goTypesTypeToRust(ut.Elem())
		}
		outerWrapper := GetOuterWrapperType()
		innerWrapper := GetInnerWrapperType()
		trackWrapperImports()
		return outerWrapper + "<" + innerWrapper + "<Option<" + goTypesTypeToRust(ut.Elem()) + ">>>"
	case *types.Map:
		TrackImport("BTreeMap")
		NoteMapValueType(ut.Elem())
		return "BTreeMap<" + goTypesMapKeyToRust(ut.Key()) + ", " + goTypesMapValueToRust(ut.Elem()) + ">"
	case *types.Chan:
		NeedGoChannel()
		return "GoChannel<" + goTypesChannelElemTypeToRust(ut.Elem()) + ">"
	case *types.Struct:
		if named, ok := types.Unalias(t).(*types.Named); ok {
			return goTypesNamedTypeToRust(named)
		}
		// The package's alias of the struct type names it before any
		// anonymous struct of the same type does (#332).
		if aliasName := packageStructAliasName(ut); aliasName != "" {
			return aliasName
		}
		if anonName := lookupAnonymousStructName(ut); anonName != "" {
			return anonName
		}
		if rustName, ok := importedStructAliasRustName(t, ut); ok {
			return rustName
		}
		return "/* unknown struct */"
	case *types.Interface:
		if ut.NumMethods() == 0 {
			return rustAnyTraitObject()
		}
		if named, ok := t.(*types.Named); ok {
			return rustLocalInterfaceTraitObject(goTypesNamedTypeToRust(named))
		}
		return rustAnyTraitObject()
	case *types.Signature:
		return signatureToBoxDynFn(ut)
	default:
		// Fallback for named types
		if named, ok := t.(*types.Named); ok {
			return goTypesNamedTypeToRust(named)
		}
		return "/* unknown type */"
	}
}

func goTypesCollectionElemTypeToRust(t types.Type) string {
	if isFunctionSignatureType(t) {
		return goTypesTypeToRustWrapped(t)
	}
	if isGoErrorType(t) {
		return goTypesTypeToRustWrapped(t)
	}
	if goTypeParamHasOrderedConstraint(t) {
		return goTypesTypeToRust(t)
	}
	if _, ok := types.Unalias(t).(*types.TypeParam); ok {
		return goTypesTypeToRustWrapped(t)
	}
	// Mirror the syntax-side rule in goCollectionElemTypeToRust: local named
	// interfaces lower to Box<dyn Trait>, which has no Default and can't be
	// nil. Wrapping the element preserves Go's nullable interface semantics.
	if _, ok := transpiledNamedInterfaceTypeNameFromTypes(t); ok {
		return goTypesTypeToRustWrapped(t)
	}
	// An element of map type is the map's handle (#318), as in
	// goCollectionElemTypeToRust.
	if _, ok := types.Unalias(t).(*types.Map); ok {
		return goTypesTypeToRustWrapped(t)
	}
	return goTypesTypeToRust(t)
}

// goTypesGoPtrElemTypeToRust renders the type parameter T of GoPtr<T> for a
// pointer's pointee type. Unlike collection elements, GoPtr::Local already
// supplies the Arc<GoCell<Option<T>>> slot, so a transpiled named interface
// stays the bare trait object — the same shape goTypesTypeToRust gives the
// type argument of a generic instantiation such as atomic.Pointer[Iface].
// Wrapping it here would double-wrap the payload and disagree with every
// instantiated GoPtr<T> producer (E0308 on each conversion arm).
func goTypesGoPtrElemTypeToRust(t types.Type) string {
	if _, ok := transpiledNamedInterfaceTypeNameFromTypes(t); ok {
		return goTypesTypeToRust(t)
	}
	// A GoPtr to a defined array type points at the array itself, as an
	// unsafe.Pointer conversion gives it, not at the newtype around its
	// cell.
	if named, ok := types.Unalias(t).(*types.Named); ok && (named.Obj() == nil || named.Obj().Pkg() == nil || !isStdlibPackage(named.Obj().Pkg().Path())) {
		if array, ok := types.Unalias(named.Underlying()).(*types.Array); ok {
			return "[" + goTypesCollectionElemTypeToRust(array.Elem()) + "; " + strconv.FormatInt(array.Len(), 10) + "]"
		}
	}
	return goTypesCollectionElemTypeToRust(t)
}

func goTypesChannelElemTypeToRust(t types.Type) string {
	if isGoErrorType(t) {
		return "Option<" + rustErrorPayloadType() + ">"
	}
	if rustType, ok := interfaceChannelElemTypeToRust(t); ok {
		return rustType
	}
	if rustType, ok := funcChannelElemTypeToRust(t); ok {
		return rustType
	}
	// A channel of maps carries the maps' handles, so the receiver gets
	// the map that was sent and a nil map stays nil (#346).
	if isUnnamedMapType(t) {
		return goTypesTypeToRustWrapped(t)
	}
	return goTypesTypeToRust(t)
}

func goTypesMapKeyToRust(t types.Type) string {
	if t == nil {
		return "()"
	}
	if ptr, ok := types.Unalias(t).Underlying().(*types.Pointer); ok {
		return goPtrKeyHelperNameForType(t) + "<" + goTypesTypeToRust(ptr.Elem()) + ">"
	}
	// Interface-typed keys: wrap in GoLocalPtrKey so the map satisfies Ord
	// via Arc/Rc pointer identity (matches Go's interface equality for
	// pointer-backed dynamic values).
	if ifaceName, ok := localNamedInterfaceTypeNameFromTypes(t); ok {
		return localInterfaceMapKeyTypeName(RustTypeNameForUse(ifaceName))
	}
	if ifaceName, ok := transpiledNamedInterfaceTypeNameFromTypes(t); ok {
		NeedGoPtrKey()
		return "GoLocalPtrKey<" + rustLocalInterfaceTraitObject(ifaceName) + ">"
	}
	if isEmptyInterfaceType(t) {
		// map[any]V keys by the value the interface holds (#440).
		NeedGoAnyKey()
		return "GoAnyKey"
	}
	if isFloatMapKeyType(t) {
		return floatMapKeyRustType(t)
	}
	if _, ok := t.(*types.Alias); ok {
		return goTypesTypeToRust(types.Unalias(t))
	}
	return goTypesTypeToRust(t)
}

func goTypesMapValueToRust(t types.Type) string {
	if t == nil {
		return "()"
	}
	if _, ok := types.Unalias(t).Underlying().(*types.Pointer); ok {
		return goTypesTypeToRust(t)
	}
	return goTypesTypeToRustWrapped(t)
}

func goTypesConstTypeToRust(t types.Type) string {
	if basic, ok := t.Underlying().(*types.Basic); ok {
		switch basic.Kind() {
		case types.String, types.UntypedString:
			return "&'static str"
		case types.UntypedBool:
			return "bool"
		case types.UntypedInt:
			return rustIntType()
		case types.UntypedRune:
			return "i32"
		case types.UntypedFloat:
			return "f64"
		}
	}
	return goTypesTypeToRust(t)
}

func goTypesReturnTypeToRust(t types.Type) string {
	if rustType, ok := recursiveFuncResultRustType(t); ok {
		return rustType
	}
	if rustType, ok := goTypeParamSliceConstraintToRust(t); ok {
		return goTypesWrappedRustType(rustType)
	}
	if rustType, ok := goTypesNamedFunctionTypeToRust(t); ok {
		return rustType
	}
	if typeIsPredeclaredCopyScalar(t) {
		return goTypesTypeToRust(types.Unalias(t))
	}
	if _, ok := t.Underlying().(*types.Pointer); ok {
		return goTypesTypeToRust(t)
	}
	if _, ok := t.Underlying().(*types.Chan); ok {
		// Channels stay bare — GoChannel<T> is already a shared cloneable
		// handle and the value-channel emitters match this shape.
		return goTypesTypeToRust(t)
	}
	return goTypesTypeToRustWrapped(t)
}

func goTypesNamedTypeToRust(named *types.Named) string {
	if named == nil || named.Obj() == nil {
		return "Unknown"
	}
	if rustType, ok := goTypesKnownStdlibNamedTypeToRust(named); ok {
		return rustType
	}
	obj := named.Obj()
	if obj.Pkg() == nil {
		return rustNamedTypeWithArgs(named, RustTypeNameForUse(obj.Name()))
	}
	typeInfo := GetTypeInfo()
	if typeInfo != nil && typeInfo.pkg != nil &&
		(obj.Pkg() == typeInfo.pkg || obj.Pkg().Path() == typeInfo.pkg.Path()) {
		return rustNamedTypeWithArgs(named, rustImplTypeNameForUse(obj.Name()))
	}
	if rustName, ok := rustTypeNameForImportedPackagePath(obj.Pkg().Path(), obj.Name()); ok {
		return rustNamedTypeWithArgs(named, rustName)
	}
	rustName := obj.Pkg().Name() + "_" + RustTypeNameForUse(obj.Name())
	if isStubBackedStdlibPackagePath(obj.Pkg().Path()) {
		RegisterExternalTypeStubNamed(named, rustName)
	}
	return rustNamedTypeWithArgs(named, rustName)
}

func rustNamedTypeWithArgs(named *types.Named, rustName string) string {
	typeArgs := named.TypeArgs()
	if typeArgs == nil || typeArgs.Len() == 0 {
		return rustName
	}
	args := make([]string, 0, typeArgs.Len())
	for i := 0; i < typeArgs.Len(); i++ {
		args = append(args, goTypesTypeToRust(typeArgs.At(i)))
	}
	return rustName + "<" + strings.Join(args, ", ") + ">"
}

func goTypesKnownStdlibNamedTypeToRust(t types.Type) (string, bool) {
	named, ok := t.(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return "", false
	}
	obj := named.Obj()
	if rustType, ok := sourceMappedStdlibStubBackedNamedIntegerRustType(named); ok {
		return rustType, true
	}
	if isSourceMappedPackagePath(obj.Pkg().Path()) {
		return "", false
	}
	switch obj.Pkg().Path() {
	case "sync":
		switch obj.Name() {
		case "WaitGroup":
			NeedWaitGroup()
			return "WaitGroup", true
		case "Mutex":
			NeedGoMutex()
			return "GoMutex", true
		case "RWMutex":
			NeedGoRWMutex()
			return "GoRWMutex", true
		case "Once":
			NeedGoOnce()
			return "GoOnce", true
		case "Cond":
			NeedGoCond()
			return "GoCond", true
		}
	case "sync/atomic":
		if obj.Name() == "Pointer" {
			NeedGoAtomicPointer()
			elemType := "()"
			if typeArgs := named.TypeArgs(); typeArgs != nil && typeArgs.Len() > 0 {
				elemType = goTypesTypeToRust(typeArgs.At(0))
			}
			return "GoAtomicPointer<" + elemType + ">", true
		}
	case "strings":
		if obj.Name() == "Builder" {
			return "String", true
		}
	case "time":
		switch obj.Name() {
		case "Time":
			NeedGoTime()
			return "GoTime", true
		case "Duration":
			return "std::time::Duration", true
		case "Timer":
			NeedGoTimer()
			return "GoTimer", true
		case "Ticker":
			NeedGoTicker()
			return "GoTicker", true
		}
	case "context":
		switch obj.Name() {
		case "Context":
			NeedGoContext()
			return "GoContext", true
		case "CancelFunc":
			NeedGoContext()
			return "GoCancelFunc", true
		case "CancelCauseFunc":
			NeedGoContext()
			return "GoCancelCauseFunc", true
		}
	}
	return "", false
}

func sourceMappedStdlibStubBackedNamedIntegerRustType(named *types.Named) (string, bool) {
	if !useStubBackedStdlibNamedIntegerInSourceMappedStdlib(named) {
		return "", false
	}
	obj := named.Obj()
	rustName := obj.Pkg().Name() + "_" + RustTypeNameForUse(obj.Name())
	RegisterExternalTypeStubNamed(named, rustName)
	return rustNamedTypeWithArgs(named, rustName), true
}

func useStubBackedStdlibNamedIntegerInSourceMappedStdlib(named *types.Named) bool {
	if named == nil || named.Obj() == nil || named.Obj().Pkg() == nil || !isNamedIntegerType(named) {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	currentPkgPath := typeInfo.pkg.Path()
	if !isStdlibPackage(currentPkgPath) || !isSourceMappedPackagePath(currentPkgPath) {
		return false
	}
	if !isStubBackedStdlibPackagePath(named.Obj().Pkg().Path()) {
		return false
	}
	_, ok := externalIntegerRustTypeForNamed(named)
	return ok
}

// importedStructAliasRustName is the Rust name of the struct that another
// package of the program writes for its alias of the unnamed struct type
// st, geo.Polar for type Polar = struct{ R, Theta float64 } in geo: a value
// of the type that this package makes or holds is one of that struct. The
// alias t names its package; a type that lost its alias is looked up in
// the packages this one imports.
func importedStructAliasRustName(t types.Type, st *types.Struct) (string, bool) {
	if alias, ok := t.(*types.Alias); ok && alias.Obj() != nil && alias.Obj().Pkg() != nil {
		if pkg := alias.Obj().Pkg(); !isStubBackedStdlibPackagePath(pkg.Path()) {
			if name := packageStructAliasGoName(pkg, st); name != "" {
				return rustTypeNameForImportedPackagePath(pkg.Path(), name)
			}
		}
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return "", false
	}
	imports := append([]*types.Package(nil), typeInfo.pkg.Imports()...)
	sort.Slice(imports, func(i, j int) bool { return imports[i].Path() < imports[j].Path() })
	for _, imp := range imports {
		if isStubBackedStdlibPackagePath(imp.Path()) {
			continue
		}
		if name := packageStructAliasGoName(imp, st); name != "" {
			return rustTypeNameForImportedPackagePath(imp.Path(), name)
		}
	}
	return "", false
}

func rustTypeNameForImportedPackagePath(pkgPath, name string) (string, bool) {
	if pkgPath == "" {
		return "", false
	}
	ctx := GetTranspileContext()
	if ctx != nil && ctx.PackageMapping != nil {
		if crateName, ok := ctx.PackageMapping[pkgPath]; ok {
			TrackGeneratedCrateDependency(crateName)
			if moduleName := importedPackageTypeModuleName(ctx, pkgPath, name); moduleName != "" {
				return crateName + "::" + moduleName + "::" + RustTypeNameForPackageUse(pkgPath, name), true
			}
			return crateName + "::" + RustTypeNameForPackageUse(pkgPath, name), true
		}
	}
	if isStdlibPackage(pkgPath) {
		return "", false
	}
	return RustCrateNameForGoImportPath(pkgPath) + "::" + RustTypeNameForPackageUse(pkgPath, name), true
}

func importedPackageTypeModuleName(ctx *TranspileContext, pkgPath, name string) string {
	if ctx == nil || ctx.Session == nil || ctx.Session.PackageTypeModuleNames == nil {
		return ""
	}
	typeModules := ctx.Session.PackageTypeModuleNames[pkgPath]
	if typeModules == nil {
		return ""
	}
	return typeModules[name]
}

// goTypesTypeToRustWrapped converts a go/types.Type to the wrapped Rust type string
func goTypesTypeToRustWrapped(t types.Type) string {
	base := goTypesTypeToRust(t)
	return goTypesWrappedRustType(base)
}

func goTypesWrappedRustType(base string) string {
	outerWrapper := GetOuterWrapperType()
	innerWrapper := GetInnerWrapperType()
	trackWrapperImports()
	return outerWrapper + "<" + innerWrapper + "<Option<" + base + ">>>"
}

func goTypesParamTypeToRust(t types.Type) string {
	if interfaceName, ok := transpiledNamedInterfaceTypeNameFromTypes(t); ok {
		return rustLocalInterfaceParam(interfaceName)
	}
	if rustType, ok := goTypesNamedFunctionTypeToRust(t); ok {
		return rustType
	}
	if goTypeParamHasOrderedConstraint(t) {
		return goTypesTypeToRust(t)
	}
	if rustType, ok := goTypeParamSliceConstraintToRust(t); ok {
		return goTypesWrappedRustType(rustType)
	}
	if _, ok := types.Unalias(t).Underlying().(*types.Pointer); ok {
		return goTypesTypeToRust(t)
	}
	if isBareChannelType(t) {
		// A channel parameter is the bare channel, as a function or method
		// declared with it takes it, so a func value, an interface method's
		// forwarder and the declaration agree.
		return goTypesTypeToRust(t)
	}
	return goTypesTypeToRustWrapped(t)
}

// isChannelTypeExpr reports whether expr names a type whose values are the
// bare channel: chan T, or a defined channel type with no methods.
func isChannelTypeExpr(expr ast.Expr) bool {
	expr = unwrapParens(expr)
	if _, ok := expr.(*ast.ChanType); ok {
		return true
	}
	typ, ok := typeInfoTypeForTypeExpr(expr)
	return ok && isBareDefinedChannelType(typ)
}

// isBareChannelType reports whether a value of t is the bare channel:
// chan T, or a defined channel type with no methods.
func isBareChannelType(t types.Type) bool {
	if t == nil {
		return false
	}
	if _, ok := types.Unalias(t).(*types.Chan); ok {
		return true
	}
	return isBareDefinedChannelType(t)
}

// isBareDefinedChannelType reports whether t is a defined channel type with
// no methods, type Results chan int. Its Rust type is an alias of the
// channel's, so a value of it is the bare channel, as one of chan int is,
// and converts to and from it as Go assigns it.
func isBareDefinedChannelType(t types.Type) bool {
	named, ok := types.Unalias(t).(*types.Named)
	if !ok || named.TypeParams().Len() > 0 || named.TypeArgs().Len() > 0 {
		return false
	}
	if _, isChan := named.Underlying().(*types.Chan); !isChan {
		return false
	}
	// A defined channel type with methods stays a newtype: its methods, a
	// String among them, need a type of their own to be implemented on.
	return named.NumMethods() == 0
}

func goTypesNamedFunctionTypeToRust(t types.Type) (string, bool) {
	named, ok := types.Unalias(t).(*types.Named)
	if !ok || named.Obj() == nil {
		return "", false
	}
	if named.Obj().Pkg() != nil && isStubBackedStdlibPackagePath(named.Obj().Pkg().Path()) {
		return "", false
	}
	if _, ok := types.Unalias(named.Underlying()).(*types.Signature); !ok {
		return "", false
	}
	return goTypesNamedTypeToRust(named), true
}

func isFunctionSignatureType(t types.Type) bool {
	_, ok := signatureFromType(t)
	return ok
}

func isFunctionSignatureDerefExpression(expr ast.Expr) bool {
	if paren, ok := expr.(*ast.ParenExpr); ok {
		expr = paren.X
	}
	var target ast.Expr
	switch deref := expr.(type) {
	case *ast.StarExpr:
		target = deref.X
	case *ast.UnaryExpr:
		if deref.Op != token.MUL {
			return false
		}
		target = deref.X
	default:
		return false
	}
	if ident, ok := target.(*ast.Ident); ok {
		if vt := GetVarTable(); vt != nil {
			if info := vt.Lookup(ident.Name); info != nil && info.RustType == "function_signature_pointer" {
				return true
			}
		}
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	if isFunctionSignatureType(typeInfo.GetType(expr)) {
		return true
	}
	if ptrType := typeInfo.GetType(target); ptrType != nil {
		if ptr, ok := types.Unalias(ptrType).Underlying().(*types.Pointer); ok {
			return isFunctionSignatureType(ptr.Elem())
		}
	}
	return false
}

func isPointerDerefExpression(expr ast.Expr) bool {
	if paren, ok := expr.(*ast.ParenExpr); ok {
		expr = paren.X
	}
	switch deref := expr.(type) {
	case *ast.StarExpr:
		return true
	case *ast.UnaryExpr:
		return deref.Op == token.MUL
	default:
		return false
	}
}

func isFunctionSignatureTypeExpr(expr ast.Expr) bool {
	if _, ok := expr.(*ast.FuncType); ok {
		return true
	}
	if ident, ok := expr.(*ast.Ident); ok && IsFunctionTypeAlias(ident.Name) {
		return true
	}
	if named, ok := namedTypeForTypeExpr(expr); ok {
		return isFunctionSignatureType(named)
	}
	return false
}

func signatureFromType(t types.Type) (*types.Signature, bool) {
	if t == nil {
		return nil, false
	}
	t = types.Unalias(t)
	if sig, ok := t.(*types.Signature); ok {
		return sig, true
	}
	if named, ok := t.(*types.Named); ok {
		if sig, ok := types.Unalias(named.Underlying()).(*types.Signature); ok {
			return sig, true
		}
	}
	if sig, ok := types.Unalias(t.Underlying()).(*types.Signature); ok {
		return sig, true
	}
	return nil, false
}

func signatureToBoxDynFnWithParamShape(sig *types.Signature, paramType func(types.Type) string) string {
	return signatureToBoxDynFnWithIndexedParamShape(sig, func(_ int, typ types.Type) string {
		return paramType(typ)
	})
}

func signatureToBoxDynFnWithIndexedParamShape(sig *types.Signature, paramType func(int, types.Type) string) string {
	var paramTypes []string
	params := sig.Params()
	for i := 0; i < params.Len(); i++ {
		paramTypes = append(paramTypes, paramType(i, params.At(i).Type()))
	}

	var returnType string
	results := sig.Results()
	if results.Len() == 0 {
		returnType = "()"
	} else if results.Len() == 1 {
		returnType = goTypesReturnTypeToRust(results.At(0).Type())
	} else {
		var retTypes []string
		for i := 0; i < results.Len(); i++ {
			retTypes = append(retTypes, goTypesReturnTypeToRust(results.At(i).Type()))
		}
		returnType = "(" + strings.Join(retTypes, ", ") + ")"
	}

	paramsStr := strings.Join(paramTypes, ", ")
	return funcValueRustType(paramsStr, returnType)
}

func signatureToGoPtrAwareBoxDynFn(sig *types.Signature, infos map[int]goPtrResultInfo, paramType func(types.Type) string) string {
	return signatureToBoxDynFnWithIndexedParamShape(sig, func(index int, typ types.Type) string {
		if info, ok := infos[index]; ok && goPtrResultElemRustType(info) != "" {
			NeedSliceElemPtr()
			return "GoPtr<" + goPtrResultElemRustType(info) + ">"
		}
		return paramType(typ)
	})
}

// signatureToBoxDynFn converts a go/types Signature to a boxed Go function
// string. Its parameters take the shape generated Go-level parameter
// declarations take, an interface of any package as its wrapped nilable
// handle, so a func type written from go/types, one written from its AST type
// expression, a func literal and the call of a func value all agree, whether
// the func type is named or not and whichever package declares it.
func signatureToBoxDynFn(sig *types.Signature) string {
	return signatureToBoxDynFnWithParamShape(sig, goTypesParamTypeToRust)
}

// arrayZeroValueFromFn writes the zero value of an array of n elements. The
// length is spelled out: an array inside another one, [3][3]int{}, has no
// type annotation to take it from.
func arrayZeroValueFromFn(n int64, elem types.Type, elemZero string) string {
	if named, ok := types.Unalias(elem).(*types.Named); ok && elemZero == "Default::default()" && named.TypeArgs() == nil &&
		named.Obj().Pkg() != nil && !isStubBackedStdlibPackagePath(named.Obj().Pkg().Path()) {
		if _, isStruct := named.Underlying().(*types.Struct); isStruct {
			elemZero = goTypesNamedTypeToRust(named) + "::default()"
		}
	}
	return fmt.Sprintf("std::array::from_fn::<_, %d, _>(|_| %s)", n, elemZero)
}

// bareSliceZeroValue is the zero value of a slice held bare, such as an
// element of a [][]byte or a [256][]byte: the nil slice. A std Vec has no
// nil state, so without GoSlice it is an empty Vec.
func bareSliceZeroValue() string {
	if goSliceModeEnabled() {
		return "Vec::nil()"
	}
	return "vec![]"
}

// recursiveFuncResultRustType returns the result type a function returning
// t has in Rust when t is a function type that returns itself, the state
// function idiom: type stateFn func(*lexer) stateFn. A type alias can't
// name itself, so such a function returns stateFnRet, a struct around a
// stateFn value; a return wraps its value in it and a call takes the value
// out (recursiveFuncResult).
func recursiveFuncResultRustType(t types.Type) (string, bool) {
	named, ok := recursiveFuncResult(t)
	if !ok {
		return "", false
	}
	return goTypesNamedTypeToRust(named) + "Ret", true
}

// recursiveFuncResult reports whether t is a defined function type whose
// one result is t itself.
func recursiveFuncResult(t types.Type) (*types.Named, bool) {
	if t == nil {
		return nil, false
	}
	named, ok := types.Unalias(t).(*types.Named)
	if !ok || named.TypeArgs().Len() > 0 {
		return nil, false
	}
	sig, ok := named.Underlying().(*types.Signature)
	if !ok {
		return nil, false
	}
	results := sig.Results()
	if results.Len() != 1 || !types.Identical(results.At(0).Type(), named) {
		return nil, false
	}
	return named, true
}
