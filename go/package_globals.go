package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"sort"
	"strings"
	"unicode"

	"golang.org/x/tools/go/ast/astutil"
)

var functionNameOverrides map[*ast.FuncDecl]string
var functionNameOverridesByGoName map[string]string
var packageFunctionNameOverrides map[string]string
var packageMethodNameOverrides map[string]string
var packageGlobalNameOverrides map[string]string
var packageGlobalNames = make(map[string]bool)
var packageGlobalGoPtrElemRust = make(map[string]string)

func SetFunctionNameOverrides(overrides map[*ast.FuncDecl]string) {
	functionNameOverrides = overrides
	functionNameOverridesByGoName = make(map[string]string)
	for fn, name := range overrides {
		if fn.Name.Name != "init" {
			functionNameOverridesByGoName[fn.Name.Name] = name
		}
	}
}

func rustFunctionName(fn *ast.FuncDecl) string {
	if functionNameOverrides != nil {
		if name, ok := functionNameOverrides[fn]; ok {
			return name
		}
	}
	if packageFunctionNameOverrides != nil {
		if name, ok := packageFunctionNameOverrides[fn.Name.Name]; ok {
			return name
		}
	}
	return RustFunctionName(fn.Name.Name)
}

func rustFunctionNameForUse(name string) string {
	rustName := rustFunctionNameForUseUnqualified(name)
	if shadowedPackageTypeNames[rustName] > 0 {
		// A local type named read_value, imported into the block, would
		// take the call to readValue: the function is the module's (#507).
		return "self::" + rustName
	}
	return rustName
}

func rustFunctionNameForUseUnqualified(name string) string {
	if functionNameOverridesByGoName != nil {
		if rustName, ok := functionNameOverridesByGoName[name]; ok {
			return rustName
		}
	}
	if packageFunctionNameOverrides != nil {
		if rustName, ok := packageFunctionNameOverrides[name]; ok {
			return rustName
		}
	}
	return RustFunctionName(name)
}

func methodFuncForDecl(fn *ast.FuncDecl, typeInfo *TypeInfo) *types.Func {
	if fn == nil || typeInfo == nil || typeInfo.info == nil {
		return nil
	}
	obj, ok := typeInfo.info.Defs[fn.Name].(*types.Func)
	if !ok {
		return nil
	}
	return obj
}

func methodReceiverKey(recv types.Type) string {
	if recv == nil {
		return ""
	}
	recv = types.Unalias(recv)
	if ptr, ok := recv.(*types.Pointer); ok {
		recv = types.Unalias(ptr.Elem())
	}
	if named, ok := recv.(*types.Named); ok && named.Obj() != nil {
		obj := named.Obj()
		if obj.Pkg() != nil {
			return obj.Pkg().Path() + "." + obj.Name()
		}
		return obj.Name()
	}
	return types.TypeString(recv, func(pkg *types.Package) string {
		if pkg == nil {
			return ""
		}
		return pkg.Path()
	})
}

func methodOverrideKey(fn *types.Func) string {
	if fn == nil {
		return ""
	}
	sig, ok := fn.Type().(*types.Signature)
	if !ok || sig.Recv() == nil {
		return ""
	}
	recvKey := methodReceiverKey(sig.Recv().Type())
	if recvKey == "" {
		return ""
	}
	pkgPath := ""
	if fn.Pkg() != nil {
		pkgPath = fn.Pkg().Path()
	}
	return pkgPath + "\x00" + recvKey + "\x00" + fn.Name()
}

func rustMethodName(fn *ast.FuncDecl) string {
	if packageMethodNameOverrides != nil {
		if key := methodOverrideKey(methodFuncForDecl(fn, GetTypeInfo())); key != "" {
			if name, ok := packageMethodNameOverrides[key]; ok {
				return name
			}
		}
	}
	return RustFunctionName(fn.Name.Name)
}

func rustMethodNameForTypesFunc(fn *types.Func) string {
	if fn == nil {
		return ""
	}
	if packageMethodNameOverrides != nil {
		if key := methodOverrideKey(fn); key != "" {
			if name, ok := packageMethodNameOverrides[key]; ok {
				return name
			}
		}
	}
	return RustFunctionName(fn.Name())
}

func rustMethodSelectorName(sel *ast.SelectorExpr) string {
	typeInfo := GetTypeInfo()
	if typeInfo != nil && typeInfo.info != nil {
		if selection, ok := typeInfo.info.Selections[sel]; ok && selection.Kind() != types.FieldVal {
			if fn, ok := selection.Obj().(*types.Func); ok {
				if key := methodOverrideKey(fn); key != "" && packageMethodNameOverrides != nil {
					if name, ok := packageMethodNameOverrides[key]; ok {
						return name
					}
				}
			}
		}
	}
	return RustFunctionName(sel.Sel.Name)
}

func assignFunctionNames(functions []*ast.FuncDecl) map[*ast.FuncDecl]string {
	names := make(map[*ast.FuncDecl]string)
	used := make(map[string]int)
	// Seed the in-file counter with names the per-package layer has
	// already claimed. Without this, the per-file rename collides
	// with `assignPackageFunctionNames` — e.g. both `walkDir` (package
	// layer) and `WalkDir` (file layer) would each resolve to
	// `walk_dir_1`, producing two definitions with the same Rust name.
	for _, override := range packageFunctionNameOverrides {
		used[override]++
	}
	initIndex := 0
	for _, fn := range functions {
		if _, hasPkgOverride := packageFunctionNameOverrides[fn.Name.Name]; hasPkgOverride {
			// Per-package layer already chose this function's Rust name.
			// Skip the per-file rename so we don't collide with it.
			continue
		}
		rustName := RustFunctionName(fn.Name.Name)
		if fn.Name.Name == "init" {
			rustName = fmt.Sprintf("__go_init_%d", initIndex)
			initIndex++
		} else if count := used[rustName]; count > 0 {
			rustName = fmt.Sprintf("%s_%d", rustName, count)
		}
		used[RustFunctionName(fn.Name.Name)]++
		if rustName != RustFunctionName(fn.Name.Name) {
			names[fn] = rustName
		}
	}
	return names
}

type packageFunctionName struct {
	goName   string
	rustName string
	pos      token.Pos
	exported bool
}

type packageMethodName struct {
	key      string
	goName   string
	rustName string
	pos      token.Pos
	exported bool
}

func assignPackageFunctionNames(files []*ast.File) map[string]string {
	byRustName := make(map[string][]packageFunctionName)
	seenGoNames := make(map[string]bool)
	for _, file := range files {
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || fn.Name.Name == "init" || seenGoNames[fn.Name.Name] {
				continue
			}
			seenGoNames[fn.Name.Name] = true
			rustName := RustFunctionName(fn.Name.Name)
			byRustName[rustName] = append(byRustName[rustName], packageFunctionName{
				goName:   fn.Name.Name,
				rustName: rustName,
				pos:      fn.Pos(),
				exported: ast.IsExported(fn.Name.Name),
			})
		}
	}

	overrides := make(map[string]string)
	for rustName, functions := range byRustName {
		if len(functions) <= 1 {
			continue
		}
		sort.Slice(functions, func(i, j int) bool {
			if functions[i].exported != functions[j].exported {
				return functions[i].exported
			}
			if functions[i].pos != functions[j].pos {
				return functions[i].pos < functions[j].pos
			}
			return functions[i].goName < functions[j].goName
		})
		for i, fn := range functions {
			if i == 0 {
				continue
			}
			overrides[fn.goName] = fmt.Sprintf("%s_%d", rustName, i)
		}
	}
	return overrides
}

func assignPackageGlobalNameOverrides(files []*ast.File, functionOverrides map[string]string) map[string]string {
	usedRustNames := make(map[string]bool)
	seenFunctions := make(map[string]bool)
	for _, file := range files {
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || fn.Name.Name == "init" || seenFunctions[fn.Name.Name] {
				continue
			}
			seenFunctions[fn.Name.Name] = true
			rustName := RustFunctionName(fn.Name.Name)
			if functionOverrides != nil {
				if override, ok := functionOverrides[fn.Name.Name]; ok {
					rustName = override
				}
			}
			usedRustNames[rustName] = true
		}
	}

	overrides := make(map[string]string)
	seenGlobals := make(map[string]bool)
	for _, file := range files {
		for _, decl := range file.Decls {
			genDecl, ok := decl.(*ast.GenDecl)
			if !ok || genDecl.Tok != token.VAR {
				continue
			}
			for _, spec := range genDecl.Specs {
				valueSpec, ok := spec.(*ast.ValueSpec)
				if !ok {
					continue
				}
				for _, name := range valueSpec.Names {
					if name.Name == "_" || seenGlobals[name.Name] {
						continue
					}
					seenGlobals[name.Name] = true
					base := EscapeRustIdent(name.Name)
					rustName := base
					if usedRustNames[rustName] || helperBindingNames[rustName] {
						for suffix := 1; ; suffix++ {
							candidate := fmt.Sprintf("%s_%d", base, suffix)
							if !usedRustNames[candidate] && !helperBindingNames[candidate] {
								rustName = candidate
								break
							}
						}
					}
					usedRustNames[rustName] = true
					if rustName != base {
						overrides[name.Name] = rustName
					}
				}
			}
		}
	}
	return overrides
}

func assignPackageMethodNames(files []*ast.File, typeInfo *TypeInfo) map[string]string {
	byReceiverRustName := make(map[string][]packageMethodName)
	seenMethodKeys := make(map[string]bool)
	for _, file := range files {
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv == nil {
				continue
			}
			methodObj := methodFuncForDecl(fn, typeInfo)
			key := methodOverrideKey(methodObj)
			if key == "" || seenMethodKeys[key] {
				continue
			}
			seenMethodKeys[key] = true
			sig, _ := methodObj.Type().(*types.Signature)
			receiverKey := methodReceiverKey(sig.Recv().Type())
			rustName := RustFunctionName(fn.Name.Name)
			groupKey := receiverKey + "\x00" + rustName
			byReceiverRustName[groupKey] = append(byReceiverRustName[groupKey], packageMethodName{
				key:      key,
				goName:   fn.Name.Name,
				rustName: rustName,
				pos:      fn.Pos(),
				exported: ast.IsExported(fn.Name.Name),
			})
		}
	}

	overrides := make(map[string]string)
	for _, methods := range byReceiverRustName {
		if len(methods) <= 1 {
			continue
		}
		rustName := methods[0].rustName
		sort.Slice(methods, func(i, j int) bool {
			if methods[i].exported != methods[j].exported {
				return methods[i].exported
			}
			if methods[i].pos != methods[j].pos {
				return methods[i].pos < methods[j].pos
			}
			return methods[i].goName < methods[j].goName
		})
		for i, method := range methods {
			if i == 0 {
				continue
			}
			overrides[method.key] = fmt.Sprintf("%s_%d", rustName, i)
		}
	}
	return overrides
}

type packageGlobal struct {
	name          string
	rustType      string
	typ           types.Type
	goPtrStorage  bool
	goPtrElemRust string
}

func registerPackageGlobalNames(globalVars []*ast.GenDecl) {
	for _, genDecl := range globalVars {
		if genDecl == nil || genDecl.Tok != token.VAR {
			continue
		}
		for _, spec := range genDecl.Specs {
			valueSpec, ok := spec.(*ast.ValueSpec)
			if !ok {
				continue
			}
			for _, name := range valueSpec.Names {
				if name.Name != "_" {
					packageGlobalNames[name.Name] = true
				}
			}
		}
	}
}

func rustPackageGlobalName(name string) string {
	// The name of another package's variable, as crossPackageGlobalIdent
	// makes it, is already its path in that package's crate.
	if strings.Contains(name, "::") {
		return name
	}
	if packageGlobalNameOverrides != nil {
		if rustName, ok := packageGlobalNameOverrides[name]; ok {
			return rustName
		}
	}
	return rustStaticIdent(name)
}

// rustStaticIdent is the Rust name of the static that holds the
// package-level variable name. Rust's prelude has Some, None, Ok and Err in
// the value namespace, where a static is, and patterns such as None => or
// Err(e) => mean them: a variable so named, var Err = errors.New(...), takes
// a trailing underscore, as a Rust keyword does.
func rustStaticIdent(name string) string {
	switch name {
	case "Some", "None", "Ok", "Err":
		return name + "_"
	}
	return EscapeRustIdent(name)
}

func SetPackageGlobalNameOverrides(overrides map[string]string) {
	packageGlobalNameOverrides = overrides
}

func packageGlobalVisibility(name string) string {
	if ast.IsExported(name) {
		return "pub"
	}
	return "pub(crate)"
}

func isPackageGlobalIdent(ident *ast.Ident) bool {
	if ident == nil {
		return false
	}
	name := ident.Name
	if name == "_" {
		return false
	}
	if name == "nil" {
		return false
	}
	if name == "true" {
		return false
	}
	if name == "false" {
		return false
	}
	if lookupVarInfo(name) != nil {
		return false
	}
	if isConstIdent(ident) {
		return false
	}
	if _, ok := packageConstants[name]; ok {
		return false
	}
	if packageGlobalNames[name] {
		return true
	}
	return isPackageGlobalObjectIdent(ident)
}

func isPackageGlobalObjectIdent(ident *ast.Ident) bool {
	if ident == nil {
		return false
	}
	if crossPackageGlobalIdents[ident] {
		return true
	}
	name := ident.Name
	if name == "_" {
		return false
	}
	if name == "nil" {
		return false
	}
	if name == "true" {
		return false
	}
	if name == "false" {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	if typeInfo.info == nil {
		return false
	}
	if typeInfo.pkg == nil {
		return false
	}
	obj := typeInfo.GetObject(ident)
	if _, ok := obj.(*types.Var); !ok {
		return false
	}
	return obj.Parent() == typeInfo.pkg.Scope()
}

func packageGlobalPointerIdent(expr ast.Expr) (*ast.Ident, bool) {
	ident, ok := expr.(*ast.Ident)
	if !ok || !isPackageGlobalIdent(ident) {
		return nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || !typeInfo.IsPointer(ident) {
		return nil, false
	}
	return ident, true
}

// anyPackageGlobalPointerIdent is packageGlobalPointerIdent for a pointer
// variable of this package or, named pkg.Var, of another package the
// program builds, which crossPackageGlobalIdent writes as one of this
// package's own.
func anyPackageGlobalPointerIdent(expr ast.Expr) (*ast.Ident, bool) {
	if sel, ok := expr.(*ast.SelectorExpr); ok {
		if ident, ok := crossPackageGlobalIdent(sel); ok {
			expr = ident
		}
	}
	return packageGlobalPointerIdent(expr)
}

func registerPackageGlobalGoPtrStorage(name string, elemRustType string) {
	if name == "" || elemRustType == "" {
		return
	}
	if packageGlobalGoPtrElemRust == nil {
		packageGlobalGoPtrElemRust = make(map[string]string)
	}
	packageGlobalGoPtrElemRust[name] = elemRustType
}

func packageGlobalGoPtrElemRustType(ident *ast.Ident) (string, bool) {
	if ident == nil || !isPackageGlobalIdent(ident) {
		return "", false
	}
	elemRustType, ok := packageGlobalGoPtrElemRust[ident.Name]
	return elemRustType, ok
}

func sourceMappedPackageGlobalPointerSelector(expr ast.Expr) (string, string, bool) {
	sel, ok := expr.(*ast.SelectorExpr)
	if !ok {
		return "", "", false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return "", "", false
	}
	obj, ok := typeInfo.GetObject(sel.Sel).(*types.Var)
	if !ok || obj.Pkg() == nil || obj.Parent() != obj.Pkg().Scope() {
		return "", "", false
	}
	pkgPath := obj.Pkg().Path()
	if !isSourceMappedPackagePath(pkgPath) {
		return "", "", false
	}
	if _, ok := types.Unalias(obj.Type()).Underlying().(*types.Pointer); !ok {
		return "", "", false
	}
	ctx := GetTranspileContext()
	if ctx == nil || ctx.PackageMapping == nil {
		return "", "", false
	}
	crateName := ctx.PackageMapping[pkgPath]
	if crateName == "" {
		return "", "", false
	}
	return crateName, rustPackageGlobalName(obj.Name()), true
}

// writePackageGlobalPointerHandleClone writes the pointer a package-level
// pointer variable's cell holds. The cell is read in a statement of its
// own, so its lock ends there: a call later in the same expression, as in
// []*T{G, f()} where f reads G too, can lock it again (docs/core_model.md).
func writePackageGlobalPointerHandleClone(out *strings.Builder, ident *ast.Ident) {
	writeGlobalPointerCellRead(out, rustPackageGlobalName(ident.Name))
}

func writeSourceMappedPackageGlobalPointerHandleClone(out *strings.Builder, expr ast.Expr) bool {
	crateName, globalName, ok := sourceMappedPackageGlobalPointerSelector(expr)
	if !ok {
		return false
	}
	writeGlobalPointerCellRead(out, crateName+"::"+globalName)
	return true
}

func writeGlobalPointerCellRead(out *strings.Builder, global string) {
	out.WriteString("{ let __global_ptr = (*")
	out.WriteString(global)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()).clone(); __global_ptr }")
}

func writeSourceMappedPackageGlobalPointerScopedClone(out *strings.Builder, expr ast.Expr) bool {
	crateName, globalName, ok := sourceMappedPackageGlobalPointerSelector(expr)
	if !ok {
		return false
	}
	writeScopedValueClone(out, crateName+"::"+globalName)
	return true
}

func writePackageGlobalPointerPointeeClone(out *strings.Builder, ident *ast.Ident) {
	out.WriteString("{ let __global_ptr = ")
	writePackageGlobalPointerHandleClone(out, ident)
	out.WriteString("; let __global_guard = __global_ptr")
	WriteBorrowMethod(out, false)
	out.WriteString("; (*__global_guard.as_ref().unwrap()).clone() }")
}

func collectPackageGlobals(globalVars []*ast.GenDecl) []packageGlobal {
	typeInfo := GetTypeInfo()
	globals := make([]packageGlobal, 0)
	for _, genDecl := range globalVars {
		if genDecl == nil || genDecl.Tok != token.VAR {
			continue
		}
		for _, spec := range genDecl.Specs {
			valueSpec, ok := spec.(*ast.ValueSpec)
			if !ok {
				continue
			}
			for _, name := range valueSpec.Names {
				if name.Name == "_" {
					continue
				}
				registerAnonymousStructsForPackageGlobal(valueSpec, name)
				var typ types.Type
				if typeInfo != nil && typeInfo.info != nil {
					if obj, ok := typeInfo.info.Defs[name].(*types.Var); ok {
						typ = obj.Type()
					}
				}
				rustType := "/* ERROR: Type information required for package variable " + name.Name + " */ ()"
				if typ != nil {
					rustType = goTypesTypeToRust(typ)
				} else if valueSpec.Type != nil {
					rustType = goTypeToRustBase(valueSpec.Type)
				}
				if valueSpec.Type != nil {
					if functionRustType, ok := functionValueGoPtrAwareBoxTypeForNamedTypeExpr(name, valueSpec.Type); ok {
						rustType = functionRustType
					}
				}
				goPtrStorage := false
				goPtrElemRust := ""
				if info, ok := packageGlobalGoPtrInitializerInfo(valueSpec, name, typ); ok {
					goPtrStorage = true
					goPtrElemRust = goPtrResultElemRustType(info)
					rustType = "GoPtr<" + goPtrElemRust + ">"
					registerPackageGlobalGoPtrStorage(name.Name, goPtrElemRust)
					NeedSliceElemPtr()
				}
				globals = append(globals, packageGlobal{
					name:          name.Name,
					rustType:      rustType,
					typ:           typ,
					goPtrStorage:  goPtrStorage,
					goPtrElemRust: goPtrElemRust,
				})
				packageGlobalNames[name.Name] = true
				registerTypeExprCollectionInfo(name.Name, valueSpec.Type)
			}
		}
	}
	return globals
}

func packageGlobalInitializerForName(valueSpec *ast.ValueSpec, name *ast.Ident) (ast.Expr, int, bool) {
	if valueSpec == nil || name == nil || len(valueSpec.Values) == 0 {
		return nil, 0, false
	}
	for i, candidate := range valueSpec.Names {
		if candidate != name {
			continue
		}
		if len(valueSpec.Values) == len(valueSpec.Names) {
			return valueSpec.Values[i], 0, true
		}
		if len(valueSpec.Values) == 1 {
			return valueSpec.Values[0], i, true
		}
		return nil, 0, false
	}
	return nil, 0, false
}

func packageGlobalGoPtrInitializerInfo(valueSpec *ast.ValueSpec, name *ast.Ident, targetType types.Type) (goPtrResultInfo, bool) {
	expr, resultIndex, ok := packageGlobalInitializerForName(valueSpec, name)
	if !ok {
		return goPtrResultInfo{}, false
	}
	return packageGlobalGoPtrInitializerExprInfo(expr, resultIndex, targetType)
}

func packageGlobalGoPtrInitializerExprInfo(expr ast.Expr, resultIndex int, targetType types.Type) (goPtrResultInfo, bool) {
	if targetType == nil {
		return goPtrResultInfo{}, false
	}
	ptr, ok := types.Unalias(targetType).Underlying().(*types.Pointer)
	if !ok {
		return goPtrResultInfo{}, false
	}
	targetElem := coreType(ptr.Elem())
	switch e := unwrapParens(expr).(type) {
	case *ast.SelectorExpr:
		if resultIndex != 0 || !generatedGoPtrFieldForSelector(e) {
			return goPtrResultInfo{}, false
		}
		fieldInfo, ok := sliceElemPtrFieldInfoForSelector(e)
		if !ok || !sliceElemPtrElemCompatible(targetElem, goTypesCollectionElemTypeToRust(targetElem), fieldInfo) {
			return goPtrResultInfo{}, false
		}
		return goPtrResultInfo{elemRustType: sliceElemPtrFieldElemRustType(fieldInfo), elemType: fieldInfo.elemType}, true
	case *ast.CallExpr:
		info, ok := goPtrResultInfoForCall(e, resultIndex)
		if !ok || !goPtrResultElemCompatible(info, goPtrResultInfo{elemRustType: goTypesCollectionElemTypeToRust(targetElem), elemType: targetElem}) {
			return goPtrResultInfo{}, false
		}
		return info, true
	}
	return goPtrResultInfo{}, false
}

func registerAnonymousStructsForPackageGlobal(valueSpec *ast.ValueSpec, name *ast.Ident) {
	if valueSpec == nil || name == nil {
		return
	}
	if typeName, ok := anonymousStructTypeNameFromExpr(valueSpec.Type); ok {
		anonymousStructAliases[RustTypeNameForUse(name.Name)] = typeName
	} else {
		registerAnonymousStructsInTypeExpr(valueSpec.Type)
	}
	for i, candidate := range valueSpec.Names {
		if candidate != name {
			continue
		}
		if i < len(valueSpec.Values) {
			if lit, ok := valueSpec.Values[i].(*ast.CompositeLit); ok {
				if typeName, ok := anonymousStructTypeNameFromExpr(lit.Type); ok {
					anonymousStructAliases[RustTypeNameForUse(name.Name)] = typeName
				} else {
					registerAnonymousStructsInTypeExpr(lit.Type)
				}
			} else {
				registerAnonymousStructsInValueExpr(valueSpec.Values[i])
			}
		}
		return
	}
}

func anonymousStructTypeNameFromExpr(expr ast.Expr) (string, bool) {
	structType, ok := expr.(*ast.StructType)
	if !ok {
		return "", false
	}
	return generateAnonymousStructType(structType), true
}

func registerAnonymousStructsInTypeExpr(expr ast.Expr) {
	switch t := expr.(type) {
	case nil:
		return
	case *ast.StructType:
		generateAnonymousStructType(t)
	case *ast.ArrayType:
		registerAnonymousStructsInTypeExpr(t.Elt)
	case *ast.MapType:
		registerAnonymousStructsInTypeExpr(t.Key)
		registerAnonymousStructsInTypeExpr(t.Value)
	case *ast.StarExpr:
		registerAnonymousStructsInTypeExpr(t.X)
	case *ast.ChanType:
		registerAnonymousStructsInTypeExpr(t.Value)
	case *ast.Ellipsis:
		registerAnonymousStructsInTypeExpr(t.Elt)
	case *ast.FuncType:
		registerAnonymousStructsInFieldList(t.Params)
		registerAnonymousStructsInFieldList(t.Results)
	}
}

func registerAnonymousStructsInValueExpr(expr ast.Expr) {
	switch t := expr.(type) {
	case nil:
		return
	case *ast.CallExpr:
		if len(t.Args) > 0 && (isBuiltinCallNamed(t, "new") || isBuiltinCallNamed(t, "make")) {
			registerAnonymousStructsInTypeExpr(t.Args[0])
		}
		for _, arg := range t.Args {
			registerAnonymousStructsInValueExpr(arg)
		}
	case *ast.UnaryExpr:
		registerAnonymousStructsInValueExpr(t.X)
	case *ast.CompositeLit:
		registerAnonymousStructsInTypeExpr(t.Type)
		for _, elt := range t.Elts {
			if kv, ok := elt.(*ast.KeyValueExpr); ok {
				registerAnonymousStructsInValueExpr(kv.Value)
			} else {
				registerAnonymousStructsInValueExpr(elt)
			}
		}
	}
}

func registerAnonymousStructsInFieldList(fields *ast.FieldList) {
	if fields == nil {
		return
	}
	for _, field := range fields.List {
		registerAnonymousStructsInTypeExpr(field.Type)
	}
}

// hasNamedPackageGlobals reports whether the package has a package-level
// variable to declare, or a blank one, var _ = f(), whose initializer calls
// something.
func hasNamedPackageGlobals(globalVars []*ast.GenDecl) bool {
	for _, genDecl := range globalVars {
		for _, spec := range genDecl.Specs {
			valueSpec, ok := spec.(*ast.ValueSpec)
			if !ok {
				continue
			}
			for _, value := range valueSpec.Values {
				if expressionCallsOrReceives(value) {
					return true
				}
			}
			for _, name := range valueSpec.Names {
				if name.Name != "_" {
					return true
				}
			}
		}
	}
	return false
}

func TranspilePackageGlobals(out *strings.Builder, globalVars []*ast.GenDecl) {
	globals := collectPackageGlobals(globalVars)
	if len(globals) == 0 {
		if hasNamedPackageGlobals(globalVars) {
			// Only blank variables, whose initializers still run.
			transpilePackageGlobalInit(out, globals)
		}
		return
	}
	if NeedsConcurrentWrapper() && packageGlobalsHaveMapHandle(globals) {
		vis := "pub(crate) "
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.pkg != nil && typeInfo.pkg.Name() != "main" {
			vis = "pub "
		}
		writeGoGlobalMapSyncType(out, vis)
	}
	if !NeedsConcurrentWrapper() {
		// Another crate reads the exported globals of a translated package
		// through these methods, so a package's GoGlobal is public; a
		// program's stays within its crate.
		vis := "pub(crate) "
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.pkg != nil && typeInfo.pkg.Name() != "main" {
			vis = "pub "
		}
		// The variable is a cell like a local's, made on first use, and
		// address is its handle, which &g is, so a pointer to the
		// variable reaches it (#421). clone is a cell of its own holding
		// a copy, as a value argument takes: f(s) gets a copy of a slice
		// variable's header, which a later s = nil leaves as it was.
		out.WriteString(vis + "struct GoGlobal<T> {\n")
		out.WriteString("    value: std::cell::UnsafeCell<Option<std::rc::Rc<std::cell::RefCell<Option<T>>>>>,\n")
		out.WriteString("}\n")
		out.WriteString("unsafe impl<T> Sync for GoGlobal<T> {}\n")
		out.WriteString("impl<T> GoGlobal<T> {\n")
		out.WriteString("    " + vis + "const fn new() -> Self {\n")
		out.WriteString("        Self { value: std::cell::UnsafeCell::new(None) }\n")
		out.WriteString("    }\n")
		out.WriteString("    fn handle(&'static self) -> &'static std::rc::Rc<std::cell::RefCell<Option<T>>> {\n")
		out.WriteString("        unsafe { (*self.value.get()).get_or_insert_with(|| std::rc::Rc::new(std::cell::RefCell::new(None))) }\n")
		out.WriteString("    }\n")
		out.WriteString("    " + vis + "fn borrow(&'static self) -> &'static Option<T> {\n")
		out.WriteString("        unsafe { &*self.handle().as_ptr() }\n")
		out.WriteString("    }\n")
		out.WriteString("    " + vis + "fn borrow_mut(&'static self) -> &'static mut Option<T> {\n")
		out.WriteString("        unsafe { &mut *self.handle().as_ptr() }\n")
		out.WriteString("    }\n")
		out.WriteString("    " + vis + "fn clone(&'static self) -> std::rc::Rc<std::cell::RefCell<Option<T>>> where T: Clone {\n")
		out.WriteString("        std::rc::Rc::new(std::cell::RefCell::new(self.borrow().clone()))\n")
		out.WriteString("    }\n")
		out.WriteString("    " + vis + "fn address(&'static self) -> std::rc::Rc<std::cell::RefCell<Option<T>>> {\n")
		out.WriteString("        self.handle().clone()\n")
		out.WriteString("    }\n")
		if packageGlobalsHaveAny(globals) {
			// An interface value with no copy shares its source's cell,
			// which a package-level any then holds (#435).
			out.WriteString("    #[allow(dead_code)]\n")
			out.WriteString("    " + vis + "fn rebind(&'static self, handle: std::rc::Rc<std::cell::RefCell<Option<T>>>) {\n")
			out.WriteString("        unsafe { *self.value.get() = Some(handle); }\n")
			out.WriteString("    }\n")
		}
		out.WriteString("}\n\n")
		if packageGlobalsHaveMapHandle(globals) {
			writeGoGlobalMapType(out, vis)
		}
	}
	for i, global := range globals {
		if i > 0 {
			out.WriteString("\n")
		}
		if NeedsConcurrentWrapper() && packageGlobalIsMapHandle(global) {
			out.WriteString(packageGlobalVisibility(global.name))
			out.WriteString(" static ")
			out.WriteString(rustPackageGlobalName(global.name))
			out.WriteString(": std::sync::LazyLock<GoGlobalMapSync<")
			out.WriteString(global.rustType)
			out.WriteString(">> = std::sync::LazyLock::new(GoGlobalMapSync::new);\n")
		} else if NeedsConcurrentWrapper() {
			out.WriteString(packageGlobalVisibility(global.name))
			out.WriteString(" static ")
			out.WriteString(rustPackageGlobalName(global.name))
			out.WriteString(": std::sync::LazyLock<std::sync::Arc<GoCell<Option<")
			out.WriteString(global.rustType)
			out.WriteString(">>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));\n")
		} else {
			out.WriteString(packageGlobalVisibility(global.name))
			out.WriteString(" static ")
			out.WriteString(rustPackageGlobalName(global.name))
			globalType := "GoGlobal"
			if packageGlobalIsMapHandle(global) {
				globalType = "GoGlobalMap"
			}
			out.WriteString(": ")
			out.WriteString(globalType)
			out.WriteString("<")
			out.WriteString(global.rustType)
			out.WriteString("> = ")
			out.WriteString(globalType)
			out.WriteString("::new();\n")
		}
	}
	out.WriteString("\n\n")
	transpilePackageGlobalInit(out, globals)
}

// packageGlobalAddressExpr reports whether expr, the operand of &, names a
// package-level variable that a program without goroutines keeps in a
// GoGlobal, whose address method is the variable's own cell (#421). A map
// variable's clone is its map's handle already, which &m is (#321).
// packageGlobalAnyReadsThroughCell reports whether ident is a package-level
// variable of an empty interface type in a program without goroutines,
// whose GoGlobal holds a cell of the type a local any variable is.
func packageGlobalAnyReadsThroughCell(ident *ast.Ident) bool {
	if NeedsConcurrentWrapper() {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	v, ok := typeInfo.info.Uses[ident].(*types.Var)
	if !ok || v.Pkg() == nil || v.Parent() != v.Pkg().Scope() {
		return false
	}
	return isEmptyInterfaceType(v.Type())
}

func packageGlobalAddressExpr(expr ast.Expr) bool {
	if NeedsConcurrentWrapper() {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	var ident *ast.Ident
	switch e := unwrapParens(expr).(type) {
	case *ast.Ident:
		ident = e
	case *ast.SelectorExpr:
		pkgIdent, ok := e.X.(*ast.Ident)
		if !ok {
			return false
		}
		if _, isPackage := typeInfo.info.Uses[pkgIdent].(*types.PkgName); !isPackage {
			return false
		}
		ident = e.Sel
	default:
		return false
	}
	v, ok := typeInfo.info.Uses[ident].(*types.Var)
	if !ok || v.Pkg() == nil || v.Parent() != v.Pkg().Scope() {
		return false
	}
	if _, isMap := types.Unalias(v.Type()).(*types.Map); isMap {
		return false
	}
	if ident == expr || ident == unwrapParens(expr) {
		return isPackageGlobalIdent(ident)
	}
	return true
}

// packageGlobalIsMapHandle reports whether global, a package-level variable
// of an unnamed map type, is kept as the map's handle (#328): a copy of the
// variable, an argument made from it and a pointer to it share its map, as
// a local map variable's do.
func packageGlobalIsMapHandle(global packageGlobal) bool {
	if global.typ == nil || global.goPtrStorage {
		return false
	}
	_, ok := types.Unalias(global.typ).(*types.Map)
	return ok
}

// packageGlobalsHaveAny reports whether one of globals is of an empty
// interface type.
func packageGlobalsHaveAny(globals []packageGlobal) bool {
	for _, global := range globals {
		if global.typ != nil && !global.goPtrStorage && isEmptyInterfaceType(global.typ) {
			return true
		}
	}
	return false
}

func packageGlobalsHaveMapHandle(globals []packageGlobal) bool {
	for _, global := range globals {
		if packageGlobalIsMapHandle(global) {
			return true
		}
	}
	return false
}

// writeGoGlobalMapType writes GoGlobalMap, the storage of a package-level
// map variable. It reads and writes the map as GoGlobal does, and its clone
// is the map's handle, which the copies of the variable share.
func writeGoGlobalMapType(out *strings.Builder, vis string) {
	out.WriteString(vis + "struct GoGlobalMap<T> {\n")
	out.WriteString("    value: std::cell::UnsafeCell<Option<std::rc::Rc<std::cell::RefCell<Option<T>>>>>,\n")
	out.WriteString("}\n")
	out.WriteString("unsafe impl<T> Sync for GoGlobalMap<T> {}\n")
	out.WriteString("impl<T> GoGlobalMap<T> {\n")
	out.WriteString("    " + vis + "const fn new() -> Self {\n")
	out.WriteString("        Self { value: std::cell::UnsafeCell::new(None) }\n")
	out.WriteString("    }\n")
	out.WriteString("    fn handle(&'static self) -> &'static std::rc::Rc<std::cell::RefCell<Option<T>>> {\n")
	out.WriteString("        unsafe { (*self.value.get()).get_or_insert_with(|| std::rc::Rc::new(std::cell::RefCell::new(None))) }\n")
	out.WriteString("    }\n")
	out.WriteString("    " + vis + "fn borrow(&'static self) -> &'static Option<T> {\n")
	out.WriteString("        unsafe { &*self.handle().as_ptr() }\n")
	out.WriteString("    }\n")
	out.WriteString("    " + vis + "fn borrow_mut(&'static self) -> &'static mut Option<T> {\n")
	out.WriteString("        unsafe { &mut *self.handle().as_ptr() }\n")
	out.WriteString("    }\n")
	out.WriteString("    " + vis + "fn clone(&'static self) -> std::rc::Rc<std::cell::RefCell<Option<T>>> {\n")
	out.WriteString("        self.handle().clone()\n")
	out.WriteString("    }\n")
	out.WriteString("    // Assigning a map to the variable makes it that map's handle.\n")
	out.WriteString("    " + vis + "fn set(&'static self, handle: std::rc::Rc<std::cell::RefCell<Option<T>>>) {\n")
	out.WriteString("        unsafe { *self.value.get() = Some(handle) }\n")
	out.WriteString("    }\n")
	out.WriteString("}\n\n")
}

// writeGoGlobalMapSyncType writes GoGlobalMapSync, the storage of a
// package-level map variable in a program with goroutines: the handle of the
// map the variable holds, which lock and clone reach as a global's Arc is
// reached, and which set replaces.
func writeGoGlobalMapSyncType(out *strings.Builder, vis string) {
	out.WriteString(vis + "struct GoGlobalMapSync<T> {\n")
	out.WriteString("    slot: std::sync::Mutex<std::sync::Arc<GoCell<Option<T>>>>,\n")
	out.WriteString("}\n")
	out.WriteString("// A lock of the map, which keeps the map's handle while it is held.\n")
	out.WriteString(vis + "struct GoGlobalMapGuard<T: 'static> {\n")
	out.WriteString("    guard: GoCellGuard<'static, Option<T>>,\n")
	out.WriteString("    _handle: std::sync::Arc<GoCell<Option<T>>>,\n")
	out.WriteString("}\n")
	out.WriteString("impl<T: 'static> std::ops::Deref for GoGlobalMapGuard<T> {\n")
	out.WriteString("    type Target = Option<T>;\n")
	out.WriteString("    fn deref(&self) -> &Option<T> { &self.guard }\n")
	out.WriteString("}\n")
	out.WriteString("impl<T: 'static> std::ops::DerefMut for GoGlobalMapGuard<T> {\n")
	out.WriteString("    fn deref_mut(&mut self) -> &mut Option<T> { &mut self.guard }\n")
	out.WriteString("}\n")
	out.WriteString("impl<T: 'static> GoGlobalMapSync<T> {\n")
	out.WriteString("    " + vis + "fn new() -> Self {\n")
	out.WriteString("        Self { slot: std::sync::Mutex::new(std::sync::Arc::new(GoCell::new(None))) }\n")
	out.WriteString("    }\n")
	out.WriteString("    " + vis + "fn clone(&self) -> std::sync::Arc<GoCell<Option<T>>> {\n")
	out.WriteString("        self.slot.lock().unwrap().clone()\n")
	out.WriteString("    }\n")
	out.WriteString("    // Assigning a map to the variable makes it that map's handle.\n")
	out.WriteString("    " + vis + "fn set(&self, handle: std::sync::Arc<GoCell<Option<T>>>) {\n")
	out.WriteString("        *self.slot.lock().unwrap() = handle;\n")
	out.WriteString("    }\n")
	out.WriteString("    " + vis + "fn lock(&self) -> std::sync::LockResult<GoGlobalMapGuard<T>> {\n")
	out.WriteString("        let handle = self.clone();\n")
	out.WriteString("        // The guard keeps the handle, and is dropped before it.\n")
	out.WriteString("        let mutex: &'static GoCell<Option<T>> = unsafe { &*std::sync::Arc::as_ptr(&handle) };\n")
	out.WriteString("        match mutex.lock() {\n")
	out.WriteString("            Ok(guard) => Ok(GoGlobalMapGuard { guard, _handle: handle }),\n")
	out.WriteString("            Err(poisoned) => Err(std::sync::PoisonError::new(GoGlobalMapGuard { guard: poisoned.into_inner(), _handle: handle })),\n")
	out.WriteString("        }\n")
	out.WriteString("    }\n")
	out.WriteString("}\n\n")
}

// packageGlobalIdentIsMapHandle reports whether ident is a package-level
// variable kept in a GoGlobalMap or a GoGlobalMapSync.
func packageGlobalIdentIsMapHandle(ident *ast.Ident) bool {
	if ident == nil || !isPackageGlobalIdent(ident) {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	obj, ok := typeInfo.info.Uses[ident].(*types.Var)
	if !ok || obj.Pkg() == nil || obj.Parent() != obj.Pkg().Scope() {
		return false
	}
	_, isMap := types.Unalias(obj.Type()).(*types.Map)
	return isMap
}

func transpilePackageGlobalInit(out *strings.Builder, globals []packageGlobal) {
	typeInfo := GetTypeInfo()
	hasInitOrder := typeInfo != nil && typeInfo.info != nil
	useHelpers := hasInitOrder && packageWideInitHelpersEnabled()

	out.WriteString("fn __go_init_globals() {\n")
	if useHelpers {
		out.WriteString("    self::__go_zero_globals();\n")
	} else {
		writePackageGlobalZeroAssignments(out, globals)
	}
	if !hasInitOrder {
		out.WriteString("    /* ERROR: Type information required for package variable initialization order */\n")
		out.WriteString("    unimplemented!();\n")
		out.WriteString("}\n")
		return
	}

	globalByName := make(map[string]packageGlobal, len(globals))
	for _, global := range globals {
		globalByName[global.name] = global
	}
	for i, init := range typeInfo.info.InitOrder {
		if !initializerHasPackageGlobal(init, globalByName) && !blankInitializerRuns(init) {
			continue
		}
		if useHelpers {
			fmt.Fprintf(out, "    self::__go_init_order_%d();\n", i)
		} else {
			writePackageGlobalInitializer(out, init, globalByName)
		}
	}
	out.WriteString("}\n")

	if useHelpers {
		transpilePackageGlobalZeroHelper(out, globals)
		transpilePackageGlobalOrderHelpers(out, globalByName, typeInfo.info.InitOrder)
	}
}

func writePackageGlobalInitializer(out *strings.Builder, init *types.Initializer, globalByName map[string]packageGlobal) {
	if blankInitializerRuns(init) {
		// var _ = f() runs f in its turn, for what it does.
		out.WriteString("    let _ = ")
		TranspileExpression(out, init.Rhs)
		out.WriteString(";\n")
		return
	}
	if len(init.Lhs) == 1 {
		writePackageGlobalSingleInit(out, globalByName[bindingName(init.Lhs[0])], init.Rhs)
	} else {
		writePackageGlobalMultiValueInit(out, init, globalByName)
	}
}

func writePackageGlobalSingleInit(out *strings.Builder, global packageGlobal, rhs ast.Expr) {
	if writePackageGlobalErrorHandleInit(out, global, rhs) {
		return
	}
	if writePackageGlobalAnyHandleInit(out, global, rhs) {
		return
	}
	if writePackageGlobalInterfaceHandleInit(out, global, rhs) {
		return
	}
	if writePackageGlobalCompositeInit(out, global, rhs) {
		return
	}
	out.WriteString("    *")
	out.WriteString(rustPackageGlobalName(global.name))
	WriteBorrowMethod(out, true)
	out.WriteString(" = Some(")
	writePackageGlobalInitValue(out, rhs, global.typ)
	out.WriteString(");\n")
}

func packageWideInitHelpersEnabled() bool {
	ctx := GetTranspileContext()
	return ctx != nil && ctx.UsePackageHelpers
}

func transpilePackageGlobalZeroHelper(out *strings.Builder, globals []packageGlobal) {
	out.WriteString("\n\npub(crate) fn __go_zero_globals() {\n")
	writePackageGlobalZeroAssignments(out, globals)
	out.WriteString("}\n")
}

func writePackageGlobalZeroAssignments(out *strings.Builder, globals []packageGlobal) {
	for _, global := range globals {
		if global.typ != nil {
			if _, isFunc := global.typ.Underlying().(*types.Signature); isFunc {
				continue
			}
		}
		out.WriteString("    *")
		out.WriteString(rustPackageGlobalName(global.name))
		WriteBorrowMethod(out, true)
		out.WriteString(" = ")
		if isGoErrorType(global.typ) || isInterfaceType(global.typ) {
			out.WriteString("None;\n")
			continue
		}
		// var m map[K]V is a nil map until it is assigned one.
		if _, isMap := types.Unalias(global.typ).(*types.Map); isMap && !global.goPtrStorage {
			out.WriteString("None;\n")
			continue
		}
		out.WriteString("Some(")
		if global.goPtrStorage {
			out.WriteString("GoPtr::nil()")
		} else if global.typ != nil {
			out.WriteString(zeroValueForTypesType(global.typ))
		} else {
			out.WriteString("Default::default()")
		}
		out.WriteString(");\n")
	}
}

func transpilePackageGlobalOrderHelpers(out *strings.Builder, globalByName map[string]packageGlobal, initOrder []*types.Initializer) {
	for i, init := range initOrder {
		if !initializerHasPackageGlobal(init, globalByName) && !blankInitializerRuns(init) {
			continue
		}
		out.WriteString("\n\npub(crate) fn __go_init_order_")
		out.WriteString(fmt.Sprintf("%d", i))
		out.WriteString("() {\n")
		writePackageGlobalInitializer(out, init, globalByName)
		out.WriteString("}\n")
	}
}

func packageInitFunctionNames(initFunctionNames map[*ast.FuncDecl]string) []packageFunctionName {
	initNames := make([]packageFunctionName, 0, len(initFunctionNames))
	for fn, name := range initFunctionNames {
		if fn.Name.Name != "init" {
			continue
		}
		initNames = append(initNames, packageFunctionName{
			rustName: name,
			pos:      fn.Pos(),
		})
	}
	sort.Slice(initNames, func(i, j int) bool {
		return initNames[i].pos < initNames[j].pos
	})
	return initNames
}

func TranspilePackageInitFunctions(out *strings.Builder, initFunctionNames map[*ast.FuncDecl]string) {
	out.WriteString("pub(crate) fn __go_init_functions() {\n")
	for _, initName := range packageInitFunctionNames(initFunctionNames) {
		out.WriteString("    self::")
		out.WriteString(initName.rustName)
		out.WriteString("();\n")
	}
	out.WriteString("}\n")
}

func TranspilePackageInitAll(out *strings.Builder, hasGlobals bool, initFunctionNames map[*ast.FuncDecl]string) {
	if packageWideInitHelpersEnabled() {
		TranspilePackageInitFunctions(out, initFunctionNames)
		out.WriteString("\n\n")
	}
	out.WriteString("pub(crate) fn __go_init_all() {\n")
	writePackageInitOnceStart(out)
	if hasGlobals {
		out.WriteString("        self::__go_init_globals();\n")
	}
	for _, initName := range packageInitFunctionNames(initFunctionNames) {
		out.WriteString("        self::")
		out.WriteString(initName.rustName)
		out.WriteString("();\n")
	}
	writePackageInitOnceEnd(out)
	out.WriteString("}\n")
}

// writePackageInitOnceStart and writePackageInitOnceEnd make a package's
// initialization run once: Go runs it before main, and a program that calls
// main again does not run it again.
func writePackageInitOnceStart(out *strings.Builder) {
	out.WriteString("    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();\n")
	out.WriteString("    __GO_INIT_ONCE.call_once(|| {\n")
}

func writePackageInitOnceEnd(out *strings.Builder) {
	out.WriteString("    });\n")
}

// blankInitializerRuns reports whether init sets only blank variables, as
// var _ = f() does, and calls or receives something: it runs only for what
// its expression does. var _ I = (*T)(nil), a compile-time check, does
// nothing.
func blankInitializerRuns(init *types.Initializer) bool {
	if len(init.Lhs) == 0 {
		return false
	}
	for _, lhs := range init.Lhs {
		if lhs.Name() != "_" {
			return false
		}
	}
	return expressionCallsOrReceives(init.Rhs)
}

func initializerHasPackageGlobal(init *types.Initializer, globalByName map[string]packageGlobal) bool {
	for _, lhs := range init.Lhs {
		if _, ok := globalByName[bindingName(lhs)]; ok {
			return true
		}
	}
	return false
}

func writePackageGlobalMultiValueInit(out *strings.Builder, init *types.Initializer, globalByName map[string]packageGlobal) {
	if writePackageGlobalCommaOkInit(out, init) {
		return
	}
	out.WriteString("    let (")
	tempNames := make([]string, len(init.Lhs))
	for i, lhs := range init.Lhs {
		if i > 0 {
			out.WriteString(", ")
		}
		if lhs.Name() == "_" {
			out.WriteString("_")
			continue
		}
		tempName := fmt.Sprintf("__go_pkg_init_%d", i)
		tempNames[i] = tempName
		out.WriteString(tempName)
	}
	out.WriteString(") = ")
	TranspileExpression(out, init.Rhs)
	out.WriteString(";\n")

	callExpr, _ := init.Rhs.(*ast.CallExpr)
	for i, lhs := range init.Lhs {
		if lhs.Name() == "_" || tempNames[i] == "" {
			continue
		}
		global, ok := globalByName[bindingName(lhs)]
		if !ok {
			continue
		}
		bareScalar := callExpr != nil && callResultIsBareScalar(callExpr, i)
		writePackageGlobalInitTempAssignment(out, global, tempNames[i], bareScalar)
	}
}

// writePackageGlobalCommaOkInit writes var v, ok = m[k], x.(T) or <-c at
// package level as the assignment v, ok = m[k] is written in a function:
// the expression has two values only in that form.
func writePackageGlobalCommaOkInit(out *strings.Builder, init *types.Initializer) bool {
	if len(init.Lhs) != 2 {
		return false
	}
	switch rhs := unwrapParens(init.Rhs).(type) {
	case *ast.IndexExpr, *ast.TypeAssertExpr:
	case *ast.UnaryExpr:
		if rhs.Op != token.ARROW {
			return false
		}
	default:
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	lhs := make([]ast.Expr, len(init.Lhs))
	for i, v := range init.Lhs {
		ident := &ast.Ident{Name: v.Name(), NamePos: v.Pos()}
		if v.Name() != "_" {
			typeInfo.info.Uses[ident] = v
		}
		lhs[i] = ident
	}
	assign := &ast.AssignStmt{Lhs: lhs, TokPos: init.Rhs.Pos(), Tok: token.ASSIGN, Rhs: []ast.Expr{init.Rhs}}
	out.WriteString("    ")
	TranspileStatement(out, assign, nil, nil, nil, nil, "    ")
	out.WriteString("\n")
	return true
}

func writePackageGlobalInitTempAssignment(out *strings.Builder, global packageGlobal, tempName string, tempBareScalar bool) {
	out.WriteString("    *")
	out.WriteString(rustPackageGlobalName(global.name))
	WriteBorrowMethod(out, true)
	out.WriteString(" = ")
	if tempBareScalar {
		out.WriteString("Some(")
		out.WriteString(tempName)
		out.WriteString(");\n")
		return
	}
	if isGoErrorType(global.typ) {
		out.WriteString("{ let mut __guard = ")
		out.WriteString(tempName)
		WriteBorrowMethod(out, true)
		out.WriteString("; __guard.take() };\n")
		return
	}
	if mapValueTypeKeepsHandle(global.typ) {
		out.WriteString("Some(")
		out.WriteString(tempName)
		out.WriteString(".clone());\n")
		return
	}
	if global.goPtrStorage {
		out.WriteString("Some(")
		out.WriteString(tempName)
		out.WriteString(".clone());\n")
		return
	}
	out.WriteString("Some((*")
	out.WriteString(tempName)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()).clone());\n")
}

func writePackageGlobalCompositeInit(out *strings.Builder, global packageGlobal, expr ast.Expr) bool {
	lit, ok := expr.(*ast.CompositeLit)
	if !ok {
		return false
	}
	mapType := packageGlobalMapLiteralType(global.typ, lit)
	if mapType != nil {
		var definedMap *types.Named
		if typeInfo := GetTypeInfo(); typeInfo != nil {
			definedMap, _, _ = namedMapTypeFromType(typeInfo.GetType(lit))
		}
		writePackageGlobalMapLiteralInit(out, rustPackageGlobalName(global.name), mapType, definedMap, lit)
		return true
	}
	sliceType := packageGlobalSliceLiteralType(global.typ, lit)
	if sliceType != nil {
		writePackageGlobalSliceLiteralInit(out, rustPackageGlobalName(global.name), global.typ, sliceType, lit)
		return true
	}
	arrayType := packageGlobalArrayLiteralType(global.typ, lit)
	if arrayType != nil {
		writePackageGlobalArrayLiteralInit(out, rustPackageGlobalName(global.name), global.typ, arrayType, lit)
		return true
	}
	return false
}

func packageGlobalMapLiteralType(globalType types.Type, lit *ast.CompositeLit) *types.Map {
	typeInfo := GetTypeInfo()
	if typeInfo != nil {
		if typ := typeInfo.GetType(lit); typ != nil {
			if mapType := underlyingMapType(typ); mapType != nil {
				return mapType
			}
		}
	}
	return underlyingMapType(globalType)
}

func underlyingMapType(typ types.Type) *types.Map {
	if typ == nil {
		return nil
	}
	typ = types.Unalias(typ)
	if mapType, ok := typ.Underlying().(*types.Map); ok {
		return mapType
	}
	return nil
}

const packageGlobalMapLiteralChunkSize = 16
const packageGlobalNestedSliceLiteralStatementThreshold = 8

func rustHelperIdentPart(name string) string {
	name = strings.TrimPrefix(name, "r#")
	var out strings.Builder
	for i, r := range name {
		if r == '_' || unicode.IsLetter(r) || (i > 0 && unicode.IsDigit(r)) {
			out.WriteRune(r)
		} else {
			out.WriteByte('_')
		}
	}
	if out.Len() == 0 {
		return "global"
	}
	return out.String()
}

// writePackageGlobalMapLiteralInit fills the global name from the map
// literal lit. A literal of a defined map type stores that type's value,
// the newtype around the map's handle.
func writePackageGlobalMapLiteralInit(out *strings.Builder, name string, mapType *types.Map, definedMap *types.Named, lit *ast.CompositeLit) {
	TrackImport("BTreeMap")
	out.WriteString("    {\n")
	if len(lit.Elts) > packageGlobalMapLiteralChunkSize {
		mapKey := goTypesMapKeyToRust(mapType.Key())
		mapValue := goTypesMapValueToRust(mapType.Elem())
		helperPrefix := "__go_init_" + rustHelperIdentPart(name) + "_map_chunk"
		for start, chunk := 0, 0; start < len(lit.Elts); start, chunk = start+packageGlobalMapLiteralChunkSize, chunk+1 {
			end := start + packageGlobalMapLiteralChunkSize
			if end > len(lit.Elts) {
				end = len(lit.Elts)
			}
			out.WriteString("        fn ")
			out.WriteString(helperPrefix)
			out.WriteString(fmt.Sprintf("_%d", chunk))
			out.WriteString("(__go_map: &mut BTreeMap<")
			out.WriteString(mapKey)
			out.WriteString(", ")
			out.WriteString(mapValue)
			out.WriteString(">) {\n")
			writePackageGlobalMapLiteralElements(out, "            ", "__go_map", mapType, lit.Elts[start:end])
			out.WriteString("        }\n")
		}
		out.WriteString("        let mut __go_map = BTreeMap::<")
		out.WriteString(mapKey)
		out.WriteString(", ")
		out.WriteString(mapValue)
		out.WriteString(">::new();\n")
		for chunk := 0; chunk*packageGlobalMapLiteralChunkSize < len(lit.Elts); chunk++ {
			out.WriteString("        ")
			out.WriteString(helperPrefix)
			out.WriteString(fmt.Sprintf("_%d", chunk))
			out.WriteString("(&mut __go_map);\n")
		}
		writePackageGlobalMapLiteralStore(out, name, definedMap)
		out.WriteString("    }\n")
		return
	}
	out.WriteString("        let mut __go_map = BTreeMap::<")
	out.WriteString(goTypesMapKeyToRust(mapType.Key()))
	out.WriteString(", ")
	out.WriteString(goTypesMapValueToRust(mapType.Elem()))
	out.WriteString(">::new();\n")
	writePackageGlobalMapLiteralElements(out, "        ", "__go_map", mapType, lit.Elts)
	writePackageGlobalMapLiteralStore(out, name, definedMap)
	out.WriteString("    }\n")
}

func writePackageGlobalMapLiteralStore(out *strings.Builder, name string, definedMap *types.Named) {
	out.WriteString("        *")
	out.WriteString(name)
	WriteBorrowMethod(out, true)
	out.WriteString(" = Some(")
	if definedMap != nil {
		out.WriteString(goTypesNamedTypeToRust(definedMap))
		out.WriteString("(")
		WriteWrapperPrefix(out)
		out.WriteString("__go_map")
		WriteWrapperSuffix(out)
		out.WriteString(")")
	} else {
		out.WriteString("__go_map")
	}
	out.WriteString(");\n")
}

func writePackageGlobalMapLiteralElements(out *strings.Builder, indent string, mapName string, mapType *types.Map, elts []ast.Expr) {
	for _, elt := range elts {
		kv, ok := elt.(*ast.KeyValueExpr)
		if !ok {
			out.WriteString(indent)
			out.WriteString("/* ERROR: Type information required for package map literal element */\n")
			out.WriteString(indent)
			out.WriteString("unimplemented!();\n")
			continue
		}
		if writePackageGlobalMapSliceValueInsert(out, indent, mapName, kv, mapType.Key(), mapType.Elem()) {
			continue
		}
		out.WriteString(indent)
		out.WriteString(mapName)
		out.WriteString(".insert(")
		writeMapLiteralKeyWithType(out, kv.Key, mapType.Key())
		out.WriteString(", ")
		writeWrappedMapValue(out, kv.Value, nil, mapType.Elem())
		out.WriteString(");\n")
	}
}

func writePackageGlobalMapSliceValueInsert(out *strings.Builder, indent string, mapName string, kv *ast.KeyValueExpr, keyType types.Type, valueType types.Type) bool {
	valueLit, ok := kv.Value.(*ast.CompositeLit)
	if !ok {
		return false
	}
	sliceType := underlyingSliceType(valueType)
	if sliceType == nil {
		return false
	}
	keyName := fmt.Sprintf("__go_map_key_%d", valueLit.Pos())
	valueName := fmt.Sprintf("__go_map_value_%d", valueLit.Pos())
	out.WriteString(indent)
	out.WriteString("let ")
	out.WriteString(keyName)
	out.WriteString(" = ")
	writeMapLiteralKeyWithType(out, kv.Key, keyType)
	out.WriteString(";\n")
	out.WriteString(indent)
	out.WriteString("let mut ")
	out.WriteString(valueName)
	out.WriteString(" = Vec::<")
	// An element of map type is the map's handle (#318).
	out.WriteString(goTypesCollectionElemTypeToRust(sliceType.Elem()))
	out.WriteString(">::new();\n")
	for _, elt := range orderedArrayLiteralValues(valueLit.Elts) {
		out.WriteString(indent)
		out.WriteString(valueName)
		out.WriteString(".push(")
		if elt == nil {
			out.WriteString(collectionElementZeroValue(sliceType.Elem()))
		} else if isEmptyInterfaceType(sliceType.Elem()) {
			// A []any value boxes its elements, as a []any literal does.
			writeNestedCollectionLiteralElement(out, elt, sliceType.Elem())
		} else if writeMapHandleElementValue(out, elt, sliceType.Elem()) {
			// A map element is its map's handle.
		} else if !writeArraySliceLiteralElementValue(out, elt, sliceType.Elem()) && !writeOwnedExpressionValue(out, elt) {
			// The element is written as the vector's element type is, an
			// error as its handle (writeGoErrorHandleValue).
			TranspileExpression(out, elt)
		}
		out.WriteString(");\n")
	}
	out.WriteString(indent)
	out.WriteString(mapName)
	out.WriteString(".insert(")
	out.WriteString(keyName)
	out.WriteString(", ")
	WriteWrapperPrefix(out)
	out.WriteString(valueName)
	WriteWrapperSuffix(out)
	out.WriteString(");\n")
	return true
}

func writePackageGlobalNestedSliceLiteralElement(out *strings.Builder, indent string, outerName string, elemName string, elemType types.Type, expr ast.Expr) bool {
	lit, ok := expr.(*ast.CompositeLit)
	if !ok {
		return false
	}
	if _, _, ok := namedSliceTypeFromType(elemType); ok {
		return false
	}
	sliceType := underlyingSliceType(elemType)
	if sliceType == nil {
		return false
	}
	values := orderedArrayLiteralValues(lit.Elts)
	if len(values) <= packageGlobalNestedSliceLiteralStatementThreshold {
		return false
	}
	out.WriteString(indent)
	out.WriteString("let mut ")
	out.WriteString(elemName)
	out.WriteString(" = Vec::<")
	out.WriteString(goTypesCollectionElemTypeToRust(sliceType.Elem()))
	out.WriteString(">::with_capacity(")
	out.WriteString(fmt.Sprintf("%d", len(values)))
	out.WriteString(");\n")
	for _, elt := range values {
		out.WriteString(indent)
		out.WriteString(elemName)
		out.WriteString(".push(")
		if elt == nil {
			out.WriteString(collectionElementZeroValue(sliceType.Elem()))
		} else if isEmptyInterfaceType(sliceType.Elem()) {
			writeNestedCollectionLiteralElement(out, elt, sliceType.Elem())
		} else if !writeArraySliceLiteralElementValue(out, elt, sliceType.Elem()) && !writeOwnedExpressionValue(out, elt) {
			TranspileExpression(out, elt)
		}
		out.WriteString(");\n")
	}
	out.WriteString(indent)
	out.WriteString("let ")
	out.WriteString(elemName)
	out.WriteString(" = ")
	out.WriteString(elemName)
	out.WriteString(".into_boxed_slice().into_vec();\n")
	out.WriteString(indent)
	out.WriteString(outerName)
	out.WriteString(".push(")
	out.WriteString(elemName)
	out.WriteString(");\n")
	return true
}

func underlyingSliceType(typ types.Type) *types.Slice {
	if typ == nil {
		return nil
	}
	typ = types.Unalias(typ)
	if sliceType, ok := typ.Underlying().(*types.Slice); ok {
		return sliceType
	}
	return nil
}

func underlyingArrayType(typ types.Type) *types.Array {
	if typ == nil {
		return nil
	}
	typ = types.Unalias(typ)
	if arrayType, ok := typ.Underlying().(*types.Array); ok {
		return arrayType
	}
	return nil
}

func packageGlobalSliceLiteralType(globalType types.Type, lit *ast.CompositeLit) *types.Slice {
	typeInfo := GetTypeInfo()
	if typeInfo != nil {
		if typ := typeInfo.GetType(lit); typ != nil {
			if sliceType := underlyingSliceType(typ); sliceType != nil {
				return sliceType
			}
		}
	}
	return underlyingSliceType(globalType)
}

func writePackageGlobalSliceLiteralInit(out *strings.Builder, name string, globalType types.Type, sliceType *types.Slice, lit *ast.CompositeLit) {
	values := orderedArrayLiteralValues(lit.Elts)
	out.WriteString("    {\n")
	out.WriteString("        let mut __go_slice = Vec::<")
	out.WriteString(goTypesCollectionElemTypeToRust(sliceType.Elem()))
	out.WriteString(">::with_capacity(")
	out.WriteString(fmt.Sprintf("%d", len(values)))
	out.WriteString(");\n")
	for i, elt := range values {
		if writePackageGlobalNestedSliceLiteralElement(out, "        ", "__go_slice", fmt.Sprintf("__go_slice_elem_%d", i), sliceType.Elem(), elt) {
			continue
		}
		out.WriteString("        __go_slice.push(")
		if elt == nil {
			out.WriteString(collectionElementZeroValue(sliceType.Elem()))
		} else if isEmptyInterfaceType(sliceType.Elem()) {
			writeNestedCollectionLiteralElement(out, elt, sliceType.Elem())
		} else if !writeArraySliceLiteralElementValue(out, elt, sliceType.Elem()) && !writeOwnedExpressionValue(out, elt) {
			TranspileExpression(out, elt)
		}
		out.WriteString(");\n")
	}
	if goSliceModeEnabled() {
		out.WriteString("        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());\n")
	} else {
		out.WriteString("        let __go_slice = __go_slice.into_boxed_slice().into_vec();\n")
	}
	out.WriteString("        *")
	out.WriteString(name)
	WriteBorrowMethod(out, true)
	out.WriteString(" = Some(")
	if named, _, ok := namedSliceTypeFromType(globalType); ok {
		out.WriteString(goTypesNamedTypeToRust(named))
		out.WriteString("(")
		WriteWrapperPrefix(out)
		out.WriteString("__go_slice")
		WriteWrapperSuffix(out)
		out.WriteString(")")
	} else {
		out.WriteString("__go_slice")
	}
	out.WriteString(");\n")
	out.WriteString("    }\n")
}

func packageGlobalArrayLiteralType(globalType types.Type, lit *ast.CompositeLit) *types.Array {
	typeInfo := GetTypeInfo()
	if typeInfo != nil {
		if typ := typeInfo.GetType(lit); typ != nil {
			if arrayType := underlyingArrayType(typ); arrayType != nil {
				return arrayType
			}
		}
	}
	return underlyingArrayType(globalType)
}

func writePackageGlobalArrayLiteralInit(out *strings.Builder, name string, globalType types.Type, arrayType *types.Array, lit *ast.CompositeLit) {
	elemRust := goTypesCollectionElemTypeToRust(arrayType.Elem())
	arrayLen := fmt.Sprintf("%d", arrayType.Len())
	out.WriteString("    {\n")
	out.WriteString("        let mut __go_array = " + stdVecPath() + "::<")
	out.WriteString(elemRust)
	out.WriteString(">::with_capacity(")
	out.WriteString(arrayLen)
	out.WriteString(");\n")
	var index, length int64
	fillTo := func(end int64) {
		if end > length {
			fmt.Fprintf(out, "        __go_array.resize_with(%d, || %s);\n", end, collectionElementZeroValue(arrayType.Elem()))
			length = end
		}
	}
	for _, elt := range lit.Elts {
		if kv, keyed := elt.(*ast.KeyValueExpr); keyed {
			key, ok := constExpressionInt64Value(kv.Key)
			if !ok {
				out.WriteString("        unimplemented!(\"type info required for array literal index\");\n    }\n")
				return
			}
			index = key
			elt = kv.Value
		}
		fillTo(index)
		if index == length {
			out.WriteString("        __go_array.push(")
		} else {
			fmt.Fprintf(out, "        __go_array[%d] = ", index)
		}
		if isEmptyInterfaceType(arrayType.Elem()) {
			writeNestedCollectionLiteralElement(out, elt, arrayType.Elem())
		} else if !writeArraySliceLiteralElementValue(out, elt, arrayType.Elem()) && !writeOwnedExpressionValue(out, elt) {
			TranspileExpression(out, elt)
		}
		if index == length {
			out.WriteString(")")
			length++
		}
		out.WriteString(";\n")
		index++
	}
	fillTo(arrayType.Len())
	out.WriteString("        let __go_array: [")
	out.WriteString(elemRust)
	out.WriteString("; ")
	out.WriteString(arrayLen)
	out.WriteString("] = match __go_array.try_into() { Ok(__go_array) => __go_array, Err(_) => panic!(\"go2rust array literal length mismatch\") };\n")
	out.WriteString("        *")
	out.WriteString(name)
	WriteBorrowMethod(out, true)
	out.WriteString(" = Some(")
	if named, _, ok := namedArrayTypeFromType(globalType); ok {
		out.WriteString(goTypesNamedTypeToRust(named))
		out.WriteString("(")
		WriteWrapperPrefix(out)
		out.WriteString("__go_array")
		WriteWrapperSuffix(out)
		out.WriteString(")")
	} else {
		out.WriteString("__go_array")
	}
	out.WriteString(");\n")
	out.WriteString("    }\n")
}

func writePackageGlobalErrorHandleInit(out *strings.Builder, global packageGlobal, expr ast.Expr) bool {
	if !isGoErrorType(global.typ) {
		return false
	}
	if ident, ok := expr.(*ast.Ident); ok && ident.Name == "nil" {
		out.WriteString("    *")
		out.WriteString(rustPackageGlobalName(global.name))
		WriteBorrowMethod(out, true)
		out.WriteString(" = None;\n")
		return true
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	exprType := typeInfo.GetType(expr)
	if concrete, ok := concreteGoErrorConversionOperand(expr, typeInfo); ok {
		out.WriteString("    *")
		out.WriteString(rustPackageGlobalName(global.name))
		WriteBorrowMethod(out, true)
		out.WriteString(" = Some(")
		writeConcreteErrorBox(out, concrete)
		out.WriteString(");\n")
		return true
	}
	if isGoErrorType(exprType) {
		out.WriteString("    { let __rhs_holder = ")
		TranspileExpressionContext(out, expr, LValue)
		out.WriteString(".clone(); let new_val = (*__rhs_holder")
		WriteBorrowMethod(out, false)
		out.WriteString(").clone(); *")
		out.WriteString(rustPackageGlobalName(global.name))
		WriteBorrowMethod(out, true)
		out.WriteString(" = new_val; }\n")
		return true
	}
	if isConcreteGoErrorValue(exprType) {
		out.WriteString("    *")
		out.WriteString(rustPackageGlobalName(global.name))
		WriteBorrowMethod(out, true)
		out.WriteString(" = Some(")
		writeConcreteErrorBox(out, expr)
		out.WriteString(");\n")
		return true
	}
	return false
}

func writePackageGlobalAnyHandleInit(out *strings.Builder, global packageGlobal, expr ast.Expr) bool {
	if !isEmptyInterfaceType(global.typ) {
		return false
	}
	out.WriteString("    *")
	out.WriteString(rustPackageGlobalName(global.name))
	WriteBorrowMethod(out, true)
	out.WriteString(" = ")
	if ident, ok := expr.(*ast.Ident); ok && ident.Name == "nil" {
		out.WriteString("None;\n")
		return true
	}
	if isEmptyInterfaceValueExpr(expr) {
		out.WriteString("{ let __rhs_holder = ")
		writeEmptyInterfaceHandleClone(out, expr)
		out.WriteString("; let __rhs_guard = __rhs_holder")
		WriteBorrowMethod(out, false)
		out.WriteString("; (*__rhs_guard).clone() };\n")
		return true
	}
	out.WriteString("Some(")
	writeInterfaceBoxedValue(out, expr)
	out.WriteString(");\n")
	return true
}

func writePackageGlobalInterfaceHandleInit(out *strings.Builder, global packageGlobal, expr ast.Expr) bool {
	if isGoErrorType(global.typ) {
		return false
	}
	ifaceName, ok := transpiledNamedInterfaceTypeNameFromTypes(global.typ)
	if !ok {
		return false
	}
	out.WriteString("    *")
	out.WriteString(rustPackageGlobalName(global.name))
	WriteBorrowMethod(out, true)
	out.WriteString(" = ")
	if ident, ok := expr.(*ast.Ident); ok && ident.Name == "nil" {
		out.WriteString("None;\n")
		return true
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		out.WriteString("unimplemented!(\"type info required to initialize package-global interface\");\n")
		return true
	}
	exprType := typeInfo.GetType(expr)
	if exprType == nil {
		out.WriteString("unimplemented!(\"type info required to initialize package-global interface\");\n")
		return true
	}
	out.WriteString("Some(")
	if _, ok := types.Unalias(exprType).Underlying().(*types.Interface); ok {
		out.WriteString("(*")
		TranspileExpressionContext(out, expr, LValue)
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap()).clone()")
	} else {
		out.WriteString("Box::new(")
		writeLocalInterfaceWrappedConstructionInnerValue(out, expr, global.typ)
		out.WriteString(") as ")
		out.WriteString(rustLocalInterfaceTraitObject(ifaceName))
	}
	out.WriteString(");\n")
	return true
}

func isPointerGlobalType(typ types.Type) bool {
	if typ == nil {
		return false
	}
	_, ok := types.Unalias(typ).Underlying().(*types.Pointer)
	return ok
}

func writePackageGlobalInitValue(out *strings.Builder, expr ast.Expr, targetType types.Type) {
	if funcLit, ok := expr.(*ast.FuncLit); ok {
		TranspileFuncLitBox(out, funcLit)
		return
	}
	if packageGlobalFunctionObjectInit(expr, targetType) {
		out.WriteString(funcValueConstructor())
		TranspileExpression(out, expr)
		out.WriteString(")")
		return
	}
	if sel, ok := expr.(*ast.SelectorExpr); ok && targetType != nil && isTypedMethodValueSelector(sel) {
		// var get = T{...}.Get: the closure bound to its receiver, as a
		// local method value is.
		if sig, ok := types.Unalias(targetType).Underlying().(*types.Signature); ok {
			writeFunctionValueExpressionBox(out, sel, sig)
			return
		}
	}
	if writePackageGlobalPointerSelectorHandleInitValue(out, expr, targetType) {
		return
	}
	if writeConstExpressionForExpectedGoType(out, expr, targetType) {
		return
	}
	if ident, ok := expr.(*ast.Ident); ok && isWrappedValueIdent(ident) {
		writeIdentValueClone(out, ident)
		return
	}
	if call, ok := expr.(*ast.CallExpr); ok {
		if ident, ok := call.Fun.(*ast.Ident); ok && (ident.Name == "len" || ident.Name == "cap") {
			TranspileExpression(out, expr)
			return
		}
		typeInfo := GetTypeInfo()
		// A translated function returns a channel bare.
		if typeInfo != nil && typeInfo.ReturnsWrappedValue(call) && !callReturnsBareChannelValue(call) && !callOfTranslatedFuncReturnsChannel(call) {
			if isPointerGlobalType(targetType) {
				TranspileExpression(out, expr)
				return
			}
			out.WriteString("(*")
			TranspileExpression(out, expr)
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().unwrap()).clone()")
			return
		}
	}
	if isAssignmentSelfWrappingExpression(expr) {
		out.WriteString("(*")
		TranspileExpression(out, expr)
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap()).clone()")
		return
	}
	TranspileExpression(out, expr)
}

func writePackageGlobalPointerSelectorHandleInitValue(out *strings.Builder, expr ast.Expr, targetType types.Type) bool {
	if !isPointerGlobalType(targetType) {
		return false
	}
	sel, ok := expr.(*ast.SelectorExpr)
	if !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	exprType := typeInfo.GetType(expr)
	if exprType == nil || !types.AssignableTo(exprType, targetType) {
		return false
	}
	if !selectorFieldValueKeepsHandle(exprType) {
		return false
	}
	writeSelectorHandleClone(out, sel)
	return true
}

func packageGlobalFunctionObjectInit(expr ast.Expr, targetType types.Type) bool {
	if targetType == nil {
		return false
	}
	if _, ok := types.Unalias(targetType).Underlying().(*types.Signature); !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	switch e := expr.(type) {
	case *ast.Ident:
		_, ok := typeInfo.GetObject(e).(*types.Func)
		return ok
	case *ast.SelectorExpr:
		// A method value, T{...}.Get, is bound to its receiver: the
		// expression writes the closure that holds it.
		if typeInfo.info != nil {
			if selection, ok := typeInfo.info.Selections[e]; ok && selection.Kind() == types.MethodVal {
				return false
			}
		}
		_, ok := typeInfo.GetObject(e.Sel).(*types.Func)
		return ok
	}
	return false
}

// crossPackageGlobalIdents holds the identifiers crossPackageGlobalIdent
// makes, and crossPackageGlobalIdentCache the one made for each selector.
var (
	crossPackageGlobalIdents       = map[*ast.Ident]bool{}
	crossPackageGlobalIdentCache   = map[*ast.SelectorExpr]*ast.Ident{}
	crossPackageGlobalsSubstituted = map[ast.Stmt]bool{}
)

// crossPackageGlobalIdent returns, for sel naming a package-level variable
// of another package whose crate the program builds, pkg.Var, an identifier
// that stands for the variable as one of this package's own does: go/types
// gives it the variable, isPackageGlobalIdent holds for it, and its name is
// the variable's path in the other crate, which rustPackageGlobalName writes
// as it is. The other package keeps the variable as this one keeps its
// own, so the lowerings of this package's variables write it.
func crossPackageGlobalIdent(sel *ast.SelectorExpr) (*ast.Ident, bool) {
	if sel == nil {
		return nil, false
	}
	if ident, ok := crossPackageGlobalIdentCache[sel]; ok {
		return ident, true
	}
	pkgIdent, ok := sel.X.(*ast.Ident)
	if !ok || !isPackageSelectorBaseIdent(pkgIdent) || !isPackageVarSelector(sel) || !packageVarSelectorUsesMappedCrate(sel) {
		return nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return nil, false
	}
	obj := typeInfo.GetObject(sel.Sel)
	tv, ok := typeInfo.info.Types[sel]
	if obj == nil || !ok {
		return nil, false
	}
	ctx := GetTranspileContext()
	crateName := ctx.PackageMapping[goPackageImports[pkgIdent.Name]]
	ident := &ast.Ident{NamePos: sel.Sel.NamePos, Name: crateName + "::" + rustStaticIdent(sel.Sel.Name)}
	typeInfo.info.Uses[ident] = obj
	typeInfo.info.Types[ident] = tv
	crossPackageGlobalIdents[ident] = true
	crossPackageGlobalIdentCache[sel] = ident
	return ident, true
}

// substituteCrossPackageGlobals replaces, in stmt, each pkg.Var naming a map
// variable of another package with the identifier crossPackageGlobalIdent
// makes for it. Such a variable holds the map's handle, which every use
// reads as it reads one of this package's own: a copy or an argument
// shares the map.
func substituteCrossPackageGlobals(stmt ast.Stmt) {
	if stmt == nil || crossPackageGlobalsSubstituted[stmt] {
		return
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return
	}
	astutil.Apply(stmt, func(c *astutil.Cursor) bool {
		if inner, ok := c.Node().(ast.Stmt); ok {
			// The statements inside are done with this one.
			crossPackageGlobalsSubstituted[inner] = true
		}
		sel, ok := c.Node().(*ast.SelectorExpr)
		if !ok {
			return true
		}
		ident, ok := crossPackageGlobalIdent(sel)
		if !ok {
			return true
		}
		if packageGlobalIdentIsMapHandle(ident) {
			c.Replace(ident)
		}
		return false
	}, nil)
}
