package main

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strconv"
	"strings"
	"unicode/utf8"
)

// RustIntegerLiteral preserves the value of a Go integer literal in Rust.
// The languages share decimal and lowercase base-prefix syntax, but Go's
// legacy octal form (0644) is decimal in Rust, and Go also accepts uppercase
// base prefixes that Rust rejects.
func RustIntegerLiteral(goLiteral string) string {
	if len(goLiteral) < 2 || goLiteral[0] != '0' {
		return goLiteral
	}
	digits := ""
	prefix := ""
	switch goLiteral[1] {
	case 'b', 'B':
		prefix, digits = "0b", goLiteral[2:]
	case 'o', 'O':
		prefix, digits = "0o", goLiteral[2:]
	case 'x', 'X':
		prefix, digits = "0x", goLiteral[2:]
	default:
		prefix, digits = "0o", goLiteral[1:]
	}
	digits = strings.ReplaceAll(digits, "_", "")
	if digits == "" {
		return "0"
	}
	return prefix + digits
}

// RustFloatFromIntegerLiteral writes the Go integer constant's decimal value
// as a Rust float literal. A Rust float cannot use an integer base prefix.
func RustFloatFromIntegerLiteral(goLiteral string) string {
	value := constant.MakeFromLiteral(goLiteral, token.INT, 0)
	if value.Kind() != constant.Int {
		return goLiteral + ".0"
	}
	return value.ExactString() + ".0"
}

func isPredeclaredTypeName(name string) bool {
	switch name {
	case "any", "bool", "byte", "complex64", "complex128", "float32", "float64",
		"int", "int8", "int16", "int32", "int64",
		"rune", "string",
		"uint", "uint8", "uint16", "uint32", "uint64", "uintptr":
		return true
	default:
		return false
	}
}

// WrapInArcMutex wraps an expression in Arc<GoCell<Option<...>>>
func WrapInArcMutex(out *strings.Builder, expr ast.Expr) {
	TrackImport("Arc")
	TrackImport("Mutex")
	out.WriteString("Arc::new(")
	out.WriteString(GetInnerWrapperType())
	out.WriteString("::new(Some(")
	TranspileExpression(out, expr)
	WriteWrapperSuffix(out)
}

// UnwrapArcMutex generates code to access the value inside Arc<GoCell<Option<...>>>
func UnwrapArcMutex(out *strings.Builder, expr ast.Expr) {
	out.WriteString("(*")
	TranspileExpression(out, expr)
	out.WriteString(".lock().unwrap().as_mut().unwrap())")
}

// WrapInRcRefCell wraps an expression in Rc<RefCell<Option<...>>>
func WrapInRcRefCell(out *strings.Builder, expr ast.Expr) {
	TrackImport("Rc")
	TrackImport("RefCell")
	out.WriteString("Rc::new(RefCell::new(Some(")
	TranspileExpression(out, expr)
	WriteWrapperSuffix(out)
}

// UnwrapRcRefCell generates code to access the value inside Rc<RefCell<Option<...>>>
func UnwrapRcRefCell(out *strings.Builder, expr ast.Expr) {
	out.WriteString("(*")
	TranspileExpression(out, expr)
	out.WriteString(".borrow_mut())")
}

// WrapValue wraps an expression in the appropriate wrapper type based on concurrency needs
func WrapValue(out *strings.Builder, expr ast.Expr) {
	if NeedsConcurrentWrapper() {
		WrapInArcMutex(out, expr)
	} else {
		WrapInRcRefCell(out, expr)
	}
}

// UnwrapValue generates code to access the value inside the appropriate wrapper type
func UnwrapValue(out *strings.Builder, expr ast.Expr) {
	if NeedsConcurrentWrapper() {
		UnwrapArcMutex(out, expr)
	} else {
		UnwrapRcRefCell(out, expr)
	}
}

// GetWrapperType returns the wrapper type string based on concurrency needs
func GetWrapperType() string {
	if NeedsConcurrentWrapper() {
		return "Arc<" + GetInnerWrapperType()
	}
	return "Rc<RefCell"
}

// GetInnerWrapperType returns just the inner wrapper (Mutex vs RefCell)
func GetInnerWrapperType() string {
	if NeedsConcurrentWrapper() {
		if goCellModeEnabled() {
			return "GoCell"
		}
		if currentContext != nil && currentContext.Imports != nil && currentContext.Imports.IsReservedName("Mutex") {
			return "StdMutex"
		}
		return "Mutex"
	}
	return "RefCell"
}

// GetOuterWrapperType returns just the outer wrapper (Arc vs Rc)
func GetOuterWrapperType() string {
	if NeedsConcurrentWrapper() {
		return "Arc"
	}
	return "Rc"
}

func trackWrapperImports() {
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
	}
}

// WriteWrapperPrefix writes the beginning of a wrapper (e.g., "Arc::new(GoCell::new(Some(")
func WriteWrapperPrefix(out *strings.Builder) {
	trackWrapperImports()
	if NeedsConcurrentWrapper() {
		out.WriteString("Arc::new(")
		out.WriteString(GetInnerWrapperType())
		out.WriteString("::new(Some(")
		// DEBUG
		// fmt.Fprintf(os.Stderr, "DEBUG: Using Arc<GoCell<>> wrapper\n")
	} else {
		out.WriteString("Rc::new(RefCell::new(Some(")
		// DEBUG
		// fmt.Fprintf(os.Stderr, "DEBUG: Using Rc<RefCell<>> wrapper\n")
	}
}

// WriteWrapperSuffix writes the end of a wrapper (")))")
func WriteWrapperSuffix(out *strings.Builder) {
	out.WriteString(")))")
}

// WriteWrapperOptionPrefix writes a wrapper around an existing Option<T>.
func WriteWrapperOptionPrefix(out *strings.Builder) {
	trackWrapperImports()
	if NeedsConcurrentWrapper() {
		out.WriteString("Arc::new(")
		out.WriteString(GetInnerWrapperType())
		out.WriteString("::new(")
	} else {
		out.WriteString("Rc::new(RefCell::new(")
	}
}

func WriteWrapperOptionSuffix(out *strings.Builder) {
	out.WriteString("))")
}

// WriteWrappedNone writes None with the appropriate wrapper (no Option, so we can't use the Prefix/Suffix functions)
func WriteWrappedNone(out *strings.Builder) {
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		out.WriteString("Arc::new(")
		out.WriteString(GetInnerWrapperType())
		out.WriteString("::new(None))")
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
		out.WriteString("Rc::new(RefCell::new(None))")
	}
}

// WriteBorrowMethod writes the appropriate borrow method (lock().unwrap() vs borrow/borrow_mut)
func WriteBorrowMethod(out *strings.Builder, mutable bool) {
	if NeedsConcurrentWrapper() {
		out.WriteString(".lock().unwrap()")
	} else if mutable {
		out.WriteString(".borrow_mut()")
	} else {
		out.WriteString(".borrow()")
	}
}

func ToSnakeCase(s string) string {
	resultStr := snakeCaseWords(s)
	// main and init keep their names, which Rust's entry point and the
	// package's init calls need.
	if s != "main" && s != "init" && caseCollidingFieldNames()[s] {
		// n beside N in a struct would both be n: the unexported one
		// takes a suffix, wherever the name is written (#387).
		resultStr += "__lower"
	}
	if isRustPathKeyword(resultStr) || s == "Clone" {
		return resultStr + "_"
	}
	if isRustKeyword(resultStr) {
		return "r#" + resultStr
	}

	return resultStr
}

// snakeCaseModuleName is ToSnakeCase for the module of a package an import
// names, which never takes the suffix of a field that collides by case: an
// import runner "os/exec" beside a field runner is still the module runner,
// which every selector through it names.
func snakeCaseModuleName(s string) string {
	resultStr := snakeCaseWords(s)
	if isRustPathKeyword(resultStr) {
		return resultStr + "_"
	}
	if isRustKeyword(resultStr) {
		return "r#" + resultStr
	}
	return resultStr
}

// snakeCaseWords is s in snake case, before any keyword escape.
func snakeCaseWords(s string) string {
	var result []byte
	for i, r := range s {
		if i > 0 && isUpper(r) {
			result = append(result, '_')
		}
		result = append(result, toLower(r))
	}
	return string(result)
}

var caseCollidingFieldNamesByPackage = map[*types.Package]map[string]bool{}

// caseCollidingFieldNames holds the unexported field names of the current
// package that share their snake case with an exported field of the same
// struct, n beside N or in beside In. Go keeps them apart; in Rust both
// would be one field, so ToSnakeCase gives the unexported one a suffix
// (#387). Only an unexported name is changed: another package cannot
// name it, so every place that writes it uses this package's set. main
// and init are never changed: a function of that name is an entry point.
func caseCollidingFieldNames() map[string]bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.info == nil {
		return nil
	}
	if names, ok := caseCollidingFieldNamesByPackage[typeInfo.pkg]; ok {
		return names
	}
	names := map[string]bool{}
	seen := map[*types.Struct]bool{}
	visit := func(st *types.Struct) {
		if seen[st] {
			return
		}
		seen[st] = true
		bySnake := map[string][]string{}
		for i := 0; i < st.NumFields(); i++ {
			name := st.Field(i).Name()
			bySnake[snakeCaseWords(name)] = append(bySnake[snakeCaseWords(name)], name)
		}
		for _, group := range bySnake {
			if len(group) < 2 {
				continue
			}
			var unexported []string
			exported := false
			for _, name := range group {
				if token.IsExported(name) {
					exported = true
				} else {
					unexported = append(unexported, name)
				}
			}
			// One unexported name beside exported ones takes the suffix;
			// two unexported ones, fooBar and foo_bar, are left as they are.
			if exported && len(unexported) == 1 {
				names[unexported[0]] = true
			}
		}
	}
	for _, tv := range typeInfo.info.Types {
		switch t := tv.Type.(type) {
		case *types.Struct:
			visit(t)
		case *types.Named:
			// A struct of another package this one uses, whose unexported
			// embedded field a promoted selector here writes: the name is
			// that package's, so it takes the same suffix (#387).
			if st, ok := t.Underlying().(*types.Struct); ok {
				visit(st)
			}
		}
	}
	for _, obj := range typeInfo.info.Defs {
		if typeName, ok := obj.(*types.TypeName); ok {
			if st, ok := typeName.Type().Underlying().(*types.Struct); ok {
				visit(st)
			}
		}
	}
	caseCollidingFieldNamesByPackage[typeInfo.pkg] = names
	return names
}

// SanitizeRustModuleName converts a string to a valid Rust module name
func SanitizeRustModuleName(s string) string {
	var result []byte
	for i, r := range s {
		// Replace hyphens and other invalid characters with underscores
		if r == '-' || r == '.' || r == '/' || r == '\\' {
			result = append(result, '_')
		} else if i > 0 && isUpper(r) {
			// Insert underscore before uppercase letters (camelCase -> snake_case)
			result = append(result, '_')
			result = append(result, toLower(r))
		} else {
			result = append(result, toLower(r))
		}
	}

	resultStr := string(result)
	if resultStr == "std" {
		return "std_"
	}
	if isRustPathKeyword(resultStr) {
		return resultStr + "_"
	}
	if isRustKeyword(resultStr) {
		return "r#" + resultStr
	}

	// Ensure the name starts with a letter or underscore
	if len(resultStr) > 0 && !((resultStr[0] >= 'a' && resultStr[0] <= 'z') || resultStr[0] == '_') {
		resultStr = "_" + resultStr
	}

	return resultStr
}

// SanitizeRustModuleFileName converts a module name to the Rust source file
// stem that rustc expects for `mod <name>;`.
func SanitizeRustModuleFileName(moduleName string) string {
	return strings.TrimPrefix(moduleName, "r#")
}

func RustCrateNameForGoImportPath(goPath string) string {
	return SanitizeRustCrateName(goPath)
}

func SanitizeRustCrateName(name string) string {
	var result []rune
	for _, r := range name {
		switch {
		case r >= 'a' && r <= 'z':
			result = append(result, r)
		case r >= 'A' && r <= 'Z':
			result = append(result, rune(toLower(r)))
		case r >= '0' && r <= '9':
			result = append(result, r)
		case r == '_':
			result = append(result, r)
		default:
			result = append(result, '_')
		}
	}
	crate := string(result)
	if len(crate) > 0 && crate[0] >= '0' && crate[0] <= '9' {
		crate = "pkg_" + crate
	}
	if isRustPathKeyword(crate) || isRustKeyword(crate) {
		crate += "_"
	}
	return crate
}

func EscapeRustIdent(s string) string {
	if isRustPathKeyword(s) {
		return s + "_"
	}
	if isRustKeyword(s) {
		return "r#" + s
	}
	return s
}

// rustTypeNameIsTaken reports whether the Go type named s in the package at
// pkgPath has a name the Rust code has already: a prelude type, or one it
// imports, as use std::fmt::{Display, Formatter} does. The type takes
// another name, an interface's trait too.
func rustTypeNameIsTaken(pkgPath, s string) bool {
	// A type declared in a function and hoisted to the top level meets the
	// runtime helpers' types there, GoChannel<T> say, and std::sync::Mutex,
	// which the file imports under its own name unless a package-level type
	// has it (#458).
	if pkgPath == "" && (isGeneratedHelperTypeName(s) || s == "Mutex") && isHoistedLocalScalarTypeName(s) {
		return true
	}
	// One named like a constant's Rust name, FOO for a constant foo, meets
	// the constant in the value namespace, where the tuple struct's
	// constructor is.
	if pkgPath == "" && isHoistedLocalScalarTypeName(s) && packageConstantHasRustName(s) {
		return true
	}
	switch s {
	case "Box", "Option", "Result", "String", "Vec":
		return true
	}
	return isRustImportedTypeName(s)
}

// isRustImportedTypeName reports whether the Rust code imports a name s,
// as use std::fmt::{Display, Formatter} does, which a Go type of that name,
// an interface's trait too (#469), cannot take. The prelude's traits the
// generated code names, as dyn Fn(...) + Send + Sync and impl Clone for
// do, are taken the same way: a Go type Fn would stand where dyn Fn
// means the trait.
func isRustImportedTypeName(s string) bool {
	switch s {
	case "Any", "Arc", "BTreeMap", "Complex", "Debug", "Display", "Duration", "Formatter", "Ord", "Rc", "RefCell":
		return true
	case "AsMut", "AsRef", "Clone", "Copy", "Default", "Drop", "Eq", "Fn", "FnMut", "FnOnce", "From", "Hash", "Into", "IntoIterator", "Iterator", "PartialEq", "PartialOrd", "Send", "Sized", "Sync":
		return true
	}
	return false
}

// packageConstantHasRustName reports whether a constant of the package
// being written is written as s in Rust under another Go name, as foo is
// FOO.
func packageConstantHasRustName(s string) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	scope := typeInfo.pkg.Scope()
	for _, name := range scope.Names() {
		if _, isConst := scope.Lookup(name).(*types.Const); isConst && name != s && rustConstName(name) == s {
			return true
		}
	}
	return false
}

// packageTypeName finds the type named s that the package at pkgPath
// declares, the package being written for an empty pkgPath.
func packageTypeName(pkgPath, s string) (*types.TypeName, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return nil, false
	}
	pkg := typeInfo.pkg
	if pkgPath != "" && pkg.Path() != pkgPath {
		pkg = importedPackage(typeInfo.pkg, pkgPath)
		if pkg == nil {
			return nil, false
		}
	}
	typeName, ok := pkg.Scope().Lookup(s).(*types.TypeName)
	return typeName, ok
}

// importedPackage finds the package at path among those from imports,
// directly or through other packages: a type of c can reach main through b.
func importedPackage(from *types.Package, path string) *types.Package {
	seen := map[*types.Package]bool{from: true}
	queue := []*types.Package{from}
	for len(queue) > 0 {
		pkg := queue[0]
		queue = queue[1:]
		for _, imported := range pkg.Imports() {
			if imported.Path() == path {
				return imported
			}
			if !seen[imported] {
				seen[imported] = true
				queue = append(queue, imported)
			}
		}
	}
	return nil
}

// packageTypeIsInterface reports whether the package at pkgPath declares an
// interface type named s.
func packageTypeIsInterface(pkgPath, s string) bool {
	typeName, ok := packageTypeName(pkgPath, s)
	if !ok {
		return false
	}
	_, isInterface := typeName.Type().Underlying().(*types.Interface)
	return isInterface
}

// packageDeclaresName reports whether the package at pkgPath declares
// anything named s at the top level: a type, or a variable, constant or
// function, which Rust puts beside a tuple struct's constructor.
func packageDeclaresName(pkgPath, s string) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	pkg := typeInfo.pkg
	if pkgPath != "" && pkg.Path() != pkgPath {
		pkg = importedPackage(typeInfo.pkg, pkgPath)
		if pkg == nil {
			return false
		}
	}
	return pkg.Scope().Lookup(s) != nil
}

// packageDeclaresLocalTypeName reports whether a function of the package at
// pkgPath declares a type named s. The package's own types and the packages
// that import it must skip the same names, so both look at the package's
// scopes rather than at the type info of the package being written.
func packageDeclaresLocalTypeName(pkgPath, s string) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	pkg := typeInfo.pkg
	if pkgPath != "" && pkg.Path() != pkgPath {
		pkg = importedPackage(typeInfo.pkg, pkgPath)
		if pkg == nil {
			return false
		}
	}
	return packageLocalTypeNames(pkg)[s]
}

// rustTakenTypeName is the name a type named s takes when s is taken: s_, or
// s__ when the package declares something named s_ too, and so on.
func rustTakenTypeName(pkgPath, s string) string {
	name := s + "_"
	for {
		declared := packageDeclaresName(pkgPath, name)
		// A function's type hoisted to the top level is beside the
		// package's types too, and a function's own type would shadow
		// the name inside that function.
		if !declared && !packageDeclaresLocalTypeName(pkgPath, name) && (pkgPath != "" || (!isHoistedLocalScalarTypeName(name) && !packageConstantHasRustName(name))) {
			return name
		}
		name += "_"
	}
}

func RustTypeNameForUse(s string) string {
	switch {
	case rustTypeNameIsTaken("", s):
		return rustTakenTypeName("", s)
	default:
		// A tuple struct named like a binding in a generated helper, such as
		// type count int, is one the helper's let count = ... cannot shadow
		// (#335). Every use of the name goes through here, so it takes
		// another name everywhere.
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.pkg != nil {
			if renamed, ok := helperBindingTypeRename(typeInfo.pkg.Path(), s); ok {
				return renamed
			}
		}
		return EscapeRustIdent(s)
	}
}

// RustTypeNameForPackageUse writes the name of a type declared in the package
// at pkgPath, which may be another package than the one being written.
func RustTypeNameForPackageUse(pkgPath, s string) string {
	if renamed, ok := helperBindingTypeRename(pkgPath, s); ok {
		return renamed
	}
	if rustTypeNameIsTaken(pkgPath, s) {
		return rustTakenTypeName(pkgPath, s)
	}
	return EscapeRustIdent(s)
}

func helperBindingTypeRename(pkgPath, s string) (string, bool) {
	if currentContext == nil || currentContext.Session == nil {
		return "", false
	}
	renamed, ok := currentContext.Session.HelperBindingTypeRenames[pkgPath][s]
	return renamed, ok
}

func RustLocalIdent(s string) string {
	// A binding renamed to <name>_local must not meet one the program gave
	// that name, so a name that ends in _local takes another _local too:
	// Count_local is Count_local_local next to a Count renamed Count_local.
	if isPackageGlobalName(s) || isPackageTupleStructTypeName(s) || strings.HasSuffix(s, "_local") || isTakenTypeNameSpelling(s) || isPackageFunctionRustName(s) {
		return EscapeRustIdent(s + "_local")
	}
	return EscapeRustIdent(s)
}

// isTakenTypeNameSpelling reports whether s is the Rust name a type of the
// package takes for a name Rust has, Display_ for a type Display: a binding
// named so would meet the type, as a binding named like a tuple struct does.
func isTakenTypeNameSpelling(s string) bool {
	base := strings.TrimRight(s, "_")
	if base == s || base == "" || !rustTypeNameIsTaken("", base) {
		return false
	}
	if _, declared := packageTypeName("", base); !declared && !isHoistedLocalScalarTypeName(base) {
		return false
	}
	return rustTakenTypeName("", base) == s
}

// isPackageTupleStructTypeName reports whether s names a package-level type that
// lowers to a Rust tuple struct (named scalars, slices, maps, channels,
// pointers, functions, arrays — anything but a plain struct/interface). A local
// or parameter sharing that name shadows the tuple struct, which Rust rejects in
// pattern position (E0530: "function parameters cannot shadow tuple structs"),
// e.g. go/types' `func (obj) setColor(color color)` where `color` is `type color
// uint32`. Renaming the binding to <name>_local — the same scheme used for
// package-global collisions — sidesteps it; type references keep the bare name.
func isPackageTupleStructTypeName(s string) bool {
	// A function's defined basic type declared in a module of its own is
	// imported into its block as a tuple struct, which a binding there
	// can't shadow (#507).
	if shadowedPackageTypeNames[s] > 0 {
		return true
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.pkg.Scope() == nil {
		return false
	}
	tn, ok := typeInfo.pkg.Scope().Lookup(s).(*types.TypeName)
	if !ok {
		// A defined basic type declared in a function and hoisted to the
		// top level is a tuple struct there too.
		return isHoistedLocalScalarTypeName(s)
	}
	named, ok := tn.Type().(*types.Named)
	if !ok {
		return false
	}
	switch named.Underlying().(type) {
	case *types.Struct, *types.Interface:
		return false
	default:
		return true
	}
}

func isPackageGlobalName(s string) bool {
	if packageGlobalNames[s] {
		return true
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.pkg.Scope() == nil {
		return false
	}
	_, ok := typeInfo.pkg.Scope().Lookup(s).(*types.Var)
	return ok
}

var localsMeetingFunctionNamesByPackage = map[*types.Package]map[string]bool{}

// isPackageFunctionRustName reports whether s is the Rust name of a package
// function that a binding named s would shadow. Go keeps a local do_it apart
// from a function doIt, but Rust spells the function do_it, so a call to it
// in the binding's scope would call the binding. A local that Go spells as
// the function, hash := hash(key), shadows it in Go as well, and keeps its
// name.
func isPackageFunctionRustName(s string) bool {
	for _, overrides := range []map[string]string{functionNameOverridesByGoName, packageFunctionNameOverrides} {
		for goName, name := range overrides {
			if name == s && goName != s {
				return true
			}
		}
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.info == nil {
		return false
	}
	names, ok := localsMeetingFunctionNamesByPackage[typeInfo.pkg]
	if !ok {
		names = localsMeetingFunctionNames(typeInfo.pkg, typeInfo.info)
		localsMeetingFunctionNamesByPackage[typeInfo.pkg] = names
	}
	return names[s]
}

// localsMeetingFunctionNames returns the names of the package's local
// bindings that are the Rust name of a package function the program spells
// otherwise, where that function is used in the binding's scope.
func localsMeetingFunctionNames(pkg *types.Package, info *types.Info) map[string]bool {
	uses := map[string][]token.Pos{}
	for ident, obj := range info.Uses {
		fn, ok := obj.(*types.Func)
		if !ok || fn.Parent() == nil || fn.Parent() != pkg.Scope() {
			continue
		}
		if rustName := RustFunctionName(fn.Name()); rustName != fn.Name() {
			uses[rustName] = append(uses[rustName], ident.Pos())
		}
	}
	names := map[string]bool{}
	if len(uses) == 0 {
		return names
	}
	// The identifier's name, not the object's: a binding renamed before
	// this, as __x is to u__x, is written by its new name.
	for ident, obj := range info.Defs {
		if obj == nil || names[ident.Name] || obj.Parent() == nil || obj.Parent() == pkg.Scope() {
			continue
		}
		for _, pos := range uses[ident.Name] {
			if pos > ident.Pos() && obj.Parent().Contains(pos) {
				names[ident.Name] = true
				break
			}
		}
	}
	return names
}

func RustIdentForUse(ident *ast.Ident) string {
	if isPackageGlobalIdent(ident) {
		return rustPackageGlobalName(ident.Name)
	}
	return RustLocalIdent(ident.Name)
}

func RustFunctionName(name string) string {
	rustName := ToSnakeCase(name)
	if rustName == "_" {
		return "__blank"
	}
	return rustName
}

// RustStringLiteral writes a Go string literal, or a constant string quoted
// as one, as a Rust string expression. Every string the program writes
// passes through here, so it is also where a format with an argument index
// is noticed: such a format usually reaches go_sprintf through a parameter.
func RustStringLiteral(goLiteral string) string {
	unquoted, err := strconv.Unquote(goLiteral)
	if err != nil {
		return goLiteral
	}
	if literalMayHoldArgIndex(unquoted) {
		NoteFormatArgIndexLiteral()
	}
	if !utf8.ValidString(unquoted) {
		var bytes strings.Builder
		bytes.WriteByte('[')
		for i, b := range []byte(unquoted) {
			if i > 0 {
				bytes.WriteString(", ")
			}
			bytes.WriteString("0x")
			bytes.WriteString(strconv.FormatInt(int64(b), 16))
			bytes.WriteString("u8")
		}
		bytes.WriteByte(']')
		return "String::from_utf8_lossy(&" + bytes.String() + ").into_owned()"
	}

	var out strings.Builder
	out.WriteByte('"')
	for _, r := range unquoted {
		switch r {
		case '\\':
			out.WriteString("\\\\")
		case '"':
			out.WriteString("\\\"")
		case '\n':
			out.WriteString("\\n")
		case '\r':
			out.WriteString("\\r")
		case '\t':
			out.WriteString("\\t")
		default:
			if r < 0x20 || r == 0x7f || r > 0x7e {
				out.WriteString("\\u{")
				out.WriteString(strconv.FormatInt(int64(r), 16))
				out.WriteByte('}')
			} else {
				out.WriteRune(r)
			}
		}
	}
	out.WriteByte('"')
	return out.String()
}

// RustCharLiteral converts a Go character (rune) literal to a Rust char
// literal, translating Go-only escapes (\a \b \f \v, octal, \uXXXX) that Rust
// rejects into Rust-safe forms. Printable ASCII chars are emitted verbatim so
// the common case (e.g. 'A', '\n') produces no snapshot churn. Mirrors
// RustStringLiteral's escaping for a single rune.
func RustCharLiteral(goLiteral string) string {
	// Only rune/char literals (single-quoted) need translation. Guarding on the
	// leading quote makes this a safe no-op for INT/FLOAT/STRING/raw literals,
	// so it can be applied at any site that emits a possibly-char BasicLit.
	if len(goLiteral) < 2 || goLiteral[0] != '\'' {
		return goLiteral
	}
	// UnquoteChar, not Unquote: '\xca' is the rune U+00CA, where Unquote
	// gives the one byte 0xca, which is no UTF-8 text.
	r, _, tail, err := strconv.UnquoteChar(goLiteral[1:len(goLiteral)-1], '\'')
	if err != nil || tail != "" || goLiteral[len(goLiteral)-1] != '\'' {
		return goLiteral
	}
	var out strings.Builder
	out.WriteByte('\'')
	switch r {
	case '\\':
		out.WriteString("\\\\")
	case '\'':
		out.WriteString("\\'")
	case '\n':
		out.WriteString("\\n")
	case '\r':
		out.WriteString("\\r")
	case '\t':
		out.WriteString("\\t")
	default:
		if r < 0x20 || r == 0x7f || r > 0x7e {
			out.WriteString("\\u{")
			out.WriteString(strconv.FormatInt(int64(r), 16))
			out.WriteByte('}')
		} else {
			out.WriteRune(r)
		}
	}
	out.WriteByte('\'')
	return out.String()
}

func isRustPathKeyword(s string) bool {
	switch s {
	case "crate", "self", "super", "true", "false":
		return true
	default:
		return false
	}
}

func isRustKeyword(s string) bool {
	switch s {
	case "as", "async", "await", "break", "const", "continue", "dyn",
		"else", "enum", "extern", "fn", "for", "if", "impl", "in", "let",
		"loop", "match", "mod", "move", "mut", "pub", "ref", "return",
		"static", "struct", "trait", "type", "unsafe", "use", "where",
		"while", "abstract", "become", "box", "do", "final", "macro", "override",
		"priv", "try", "typeof", "unsized", "virtual", "yield":
		return true
	default:
		return false
	}
}

func isUpper(r rune) bool {
	return r >= 'A' && r <= 'Z'
}

func toLower(r rune) byte {
	if r >= 'A' && r <= 'Z' {
		return byte(r + ('a' - 'A'))
	}
	return byte(r)
}
