package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"sort"
)

// A Go type implements an interface of any package, including one its own
// package does not import: a program's main can hand a *store.DB to
// api.Service as an api.Storer though neither store nor api imports the
// other, and crypto/sha256.New returns the *Digest of
// crypto/internal/fips140/sha256, which does not import hash, as a
// hash.Hash. A package writes the impls for the interfaces of the packages
// it imports (recordImportedInterfaceImplsFromPackageImports), so the impl
// such a conversion needs is written by no one.
//
// Rust wants the impl in the crate of the trait or in the crate of the
// type. Before any package is written, the program is searched for the
// conversions of a type to an interface of a package the type's package
// does not import. The impl goes in the type's crate, which then depends on
// the interface's crate, as it would if its package imported the
// interface's. When the interface's package imports the type's package,
// that dependency would be a cycle, and the conversion is left to the
// interface's package, which writes the impl with those of its own
// conversions (externalLocalInterfaceImpls): compress/gzip hands a
// *bufio.Reader to compress/flate as a flate.Reader, and flate imports
// bufio.
type crossPackageInterfaceConversion struct {
	iface    *types.Named
	concrete types.Type
}

// crossPackageImplsByTypePackage holds, for each package path, the
// conversions of its types to interfaces of packages it does not import.
var crossPackageImplsByTypePackage map[string][]crossPackageInterfaceConversion

// crossPackageImplsByInterfacePackage holds, for each package path, the
// conversions to its interfaces of types of packages it imports, which it
// writes the impls for.
var crossPackageImplsByInterfacePackage map[string][]crossPackageInterfaceConversion

// crossPackagePointerWrapperTypes holds, for each package path, the types
// whose pointer a package converts to an interface whose impl a package
// other than the type's writes: one of crossPackageImplsByInterfacePackage,
// or of the main package's interfaces. The impl is for the pointer's
// newtype, which only the type's package can declare, so it writes the
// newtype even when it implements no interface for the pointer itself.
var crossPackagePointerWrapperTypes map[string]map[string]bool

// crossPackageInterfaceImplSet is what collectCrossPackageInterfaceImpls
// finds: the conversions by the package that writes their impls.
type crossPackageInterfaceImplSet struct {
	byTypePackage       map[string][]crossPackageInterfaceConversion
	byInterfacePackage  map[string][]crossPackageInterfaceConversion
	pointerWrapperTypes map[string]map[string]bool
}

// SetCrossPackageInterfaceImpls installs the program's conversions found by
// collectCrossPackageInterfaceImpls and returns the previous set.
func SetCrossPackageInterfaceImpls(set crossPackageInterfaceImplSet) crossPackageInterfaceImplSet {
	previous := crossPackageInterfaceImplSet{
		byTypePackage:       crossPackageImplsByTypePackage,
		byInterfacePackage:  crossPackageImplsByInterfacePackage,
		pointerWrapperTypes: crossPackagePointerWrapperTypes,
	}
	crossPackageImplsByTypePackage = set.byTypePackage
	crossPackageImplsByInterfacePackage = set.byInterfacePackage
	crossPackagePointerWrapperTypes = set.pointerWrapperTypes
	return previous
}

// crossPackagePointerWrapperNeeded reports whether the package being written
// declares the pointer newtype of typeName for another package's impl.
func crossPackagePointerWrapperNeeded(typeInfo *TypeInfo, typeName string) bool {
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	return crossPackagePointerWrapperTypes[typeInfo.pkg.Path()][typeName]
}

// crossPackageInterfacePackageImplWritten reports whether the package of
// iface writes the impl of iface for named, or for its pointer newtype when
// pointer is set, because another package converts it to iface.
func crossPackageInterfacePackageImplWritten(named *types.Named, iface *types.Named, pointer bool) bool {
	if named == nil || named.Obj() == nil || iface == nil || iface.Obj() == nil || iface.Obj().Pkg() == nil {
		return false
	}
	for _, conversion := range crossPackageImplsByInterfacePackage[iface.Obj().Pkg().Path()] {
		concrete := conversion.concrete
		ptr, isPointer := concrete.(*types.Pointer)
		if isPointer != pointer {
			continue
		}
		if isPointer {
			concrete = ptr.Elem()
		}
		if types.Identical(concrete, named) && types.Identical(conversion.iface, iface) {
			return true
		}
	}
	return false
}

// crossPackageImplWritten reports whether the package of named writes the
// impl of iface for named, or for its pointer newtype when pointer is set,
// because the program converts it to iface though named's package does not
// import iface's.
func crossPackageImplWritten(named *types.Named, iface *types.Named, pointer bool) bool {
	if named == nil || named.Obj() == nil || named.Obj().Pkg() == nil || iface == nil {
		return false
	}
	for _, conversion := range crossPackageImplsByTypePackage[named.Obj().Pkg().Path()] {
		concrete := conversion.concrete
		ptr, isPointer := concrete.(*types.Pointer)
		if isPointer != pointer {
			continue
		}
		if isPointer {
			concrete = ptr.Elem()
		}
		if types.Identical(concrete, named) && types.Identical(conversion.iface, iface) {
			return true
		}
	}
	return false
}

// crossPackagePointerImplWrittenFor reports whether the package of named
// writes the pointer newtype's impl of an interface identical to iface.
func crossPackagePointerImplWrittenFor(named *types.Named, iface *types.Interface) bool {
	if named == nil || named.Obj() == nil || named.Obj().Pkg() == nil || iface == nil {
		return false
	}
	for _, conversion := range crossPackageImplsByTypePackage[named.Obj().Pkg().Path()] {
		ptr, isPointer := conversion.concrete.(*types.Pointer)
		if !isPointer || !types.Identical(ptr.Elem(), named) {
			continue
		}
		if types.Identical(conversion.iface.Underlying(), iface) {
			return true
		}
	}
	return false
}

// recordCrossPackageInterfaceImpls gives the analysis of the package being
// written the conversions of its types that the program makes to
// interfaces of packages it does not import.
func (analysis *transpileFileAnalysis) recordCrossPackageInterfaceImpls(pkgPath string) {
	for _, conversion := range crossPackageImplsByTypePackage[pkgPath] {
		analysis.recordImportedInterfaceImplForType(conversion.iface, conversion.concrete)
	}
}

// collectCrossPackageInterfaceImpls finds the conversions described above
// in every package of the program, by the package of the converted type.
func (pl *PackageLoader) collectCrossPackageInterfaceImpls() crossPackageInterfaceImplSet {
	if pl == nil {
		return crossPackageInterfaceImplSet{}
	}
	byTypePackage := map[string][]crossPackageInterfaceConversion{}
	byInterfacePackage := map[string][]crossPackageInterfaceConversion{}
	pointerWrapperTypes := map[string]map[string]bool{}
	needPointerWrapper := func(named *types.Named, concrete types.Type) {
		if _, isPointer := concrete.(*types.Pointer); !isPointer {
			return
		}
		path := named.Obj().Pkg().Path()
		if pointerWrapperTypes[path] == nil {
			pointerWrapperTypes[path] = map[string]bool{}
		}
		pointerWrapperTypes[path][named.Obj().Name()] = true
	}
	imports := map[*types.Package]map[*types.Package]bool{}
	var transitiveImports func(pkg *types.Package) map[*types.Package]bool
	transitiveImports = func(pkg *types.Package) map[*types.Package]bool {
		if seen, ok := imports[pkg]; ok {
			return seen
		}
		seen := map[*types.Package]bool{}
		imports[pkg] = seen
		for _, imported := range pkg.Imports() {
			seen[imported] = true
			for p := range transitiveImports(imported) {
				seen[p] = true
			}
		}
		return seen
	}
	written := func(pkg *types.Package) bool {
		if pkg == nil {
			return false
		}
		if pl.mainPkg != nil && pkg == pl.mainPkg.Types {
			return true
		}
		return pl.packageMapping[pkg.Path()] != ""
	}
	recorded := map[string]bool{}
	record := func(expected, actual types.Type) {
		if expected == nil || actual == nil {
			return
		}
		ifaceNamed, ok := types.Unalias(expected).(*types.Named)
		if !ok || ifaceNamed.Obj() == nil || ifaceNamed.Obj().Pkg() == nil || ifaceNamed.TypeArgs().Len() > 0 {
			return
		}
		iface, ok := ifaceNamed.Underlying().(*types.Interface)
		if !ok || iface.NumMethods() == 0 {
			return
		}
		concrete := types.Unalias(actual)
		elem := concrete
		if ptr, ok := concrete.(*types.Pointer); ok {
			elem = types.Unalias(ptr.Elem())
		}
		named, ok := elem.(*types.Named)
		if !ok || named.Obj() == nil || named.Obj().Pkg() == nil || named.TypeArgs().Len() > 0 {
			return
		}
		if _, isInterface := named.Underlying().(*types.Interface); isInterface {
			return
		}
		typePkg, ifacePkg := named.Obj().Pkg(), ifaceNamed.Obj().Pkg()
		if typePkg == ifacePkg || !written(typePkg) || !written(ifacePkg) {
			return
		}
		if pl.mainPkg != nil && ifacePkg == pl.mainPkg.Types {
			// Only the main package converts to its own interfaces, and
			// its analysis writes those impls (externalLocalInterfaceImpls).
			if types.Implements(concrete, iface) {
				needPointerWrapper(named, concrete)
			}
			return
		}
		for _, imported := range typePkg.Imports() {
			if imported == ifacePkg {
				// The type's package writes the impl already.
				return
			}
		}
		if !types.Implements(concrete, iface) {
			return
		}
		if transitiveImports(ifacePkg)[typePkg] {
			key := "iface\x00" + ifacePkg.Path() + "\x00" + types.TypeString(concrete, nil) + "\x00" + types.TypeString(ifaceNamed, nil)
			if recorded[key] {
				return
			}
			recorded[key] = true
			byInterfacePackage[ifacePkg.Path()] = append(byInterfacePackage[ifacePkg.Path()], crossPackageInterfaceConversion{iface: ifaceNamed, concrete: concrete})
			needPointerWrapper(named, concrete)
			return
		}
		key := typePkg.Path() + "\x00" + types.TypeString(concrete, nil) + "\x00" + types.TypeString(ifaceNamed, nil)
		if recorded[key] {
			return
		}
		recorded[key] = true
		byTypePackage[typePkg.Path()] = append(byTypePackage[typePkg.Path()], crossPackageInterfaceConversion{iface: ifaceNamed, concrete: concrete})
	}
	paths := make([]string, 0, len(pl.allPackages))
	for path := range pl.allPackages {
		paths = append(paths, path)
	}
	sort.Strings(paths)
	for _, path := range paths {
		pkg := pl.allPackages[path]
		if pkg == nil || pkg.TypesInfo == nil {
			continue
		}
		for _, file := range pkg.Syntax {
			collectInterfaceConversions(file, pkg.TypesInfo, record)
		}
	}
	return crossPackageInterfaceImplSet{byTypePackage: byTypePackage, byInterfacePackage: byInterfacePackage, pointerWrapperTypes: pointerWrapperTypes}
}

// collectInterfaceConversions calls record with the type each value of file
// is converted to and the value's own type, at the places Go converts a
// value implicitly or explicitly: a call's arguments, a conversion, a
// return, an assignment, a variable's initializer, the elements of a
// composite literal and a send.
func collectInterfaceConversions(file *ast.File, info *types.Info, record func(expected, actual types.Type)) {
	typeOf := func(expr ast.Expr) types.Type {
		if expr == nil {
			return nil
		}
		if tv, ok := info.Types[expr]; ok {
			return tv.Type
		}
		if ident, ok := expr.(*ast.Ident); ok {
			if obj := info.ObjectOf(ident); obj != nil {
				return obj.Type()
			}
		}
		return nil
	}
	var results []*types.Tuple
	var visit func(node ast.Node) bool
	visit = func(node ast.Node) bool {
		switch n := node.(type) {
		case *ast.FuncDecl:
			if n.Body == nil {
				return false
			}
			var sigResults *types.Tuple
			if obj, ok := info.Defs[n.Name].(*types.Func); ok {
				sigResults = obj.Type().(*types.Signature).Results()
			}
			results = append(results, sigResults)
			ast.Inspect(n.Body, visit)
			results = results[:len(results)-1]
			return false
		case *ast.FuncLit:
			var sigResults *types.Tuple
			if sig, ok := typeOf(n).(*types.Signature); ok {
				sigResults = sig.Results()
			}
			results = append(results, sigResults)
			ast.Inspect(n.Body, visit)
			results = results[:len(results)-1]
			return false
		case *ast.ReturnStmt:
			if len(results) == 0 || results[len(results)-1] == nil {
				return true
			}
			res := results[len(results)-1]
			if len(n.Results) == res.Len() {
				for i, result := range n.Results {
					record(res.At(i).Type(), typeOf(result))
				}
			} else if len(n.Results) == 1 {
				if tuple, ok := typeOf(n.Results[0]).(*types.Tuple); ok && tuple.Len() == res.Len() {
					for i := 0; i < res.Len(); i++ {
						record(res.At(i).Type(), tuple.At(i).Type())
					}
				}
			}
		case *ast.CallExpr:
			if tv, ok := info.Types[n.Fun]; ok && tv.IsType() {
				if len(n.Args) == 1 {
					record(tv.Type, typeOf(n.Args[0]))
				}
				return true
			}
			sig, ok := types.Unalias(typeOf(n.Fun)).(*types.Signature)
			if !ok {
				if fnType := typeOf(n.Fun); fnType != nil {
					sig, ok = fnType.Underlying().(*types.Signature)
				}
			}
			if !ok || sig == nil {
				return true
			}
			params := sig.Params()
			args := make([]types.Type, 0, len(n.Args))
			if len(n.Args) == 1 {
				if tuple, ok := typeOf(n.Args[0]).(*types.Tuple); ok {
					for i := 0; i < tuple.Len(); i++ {
						args = append(args, tuple.At(i).Type())
					}
				}
			}
			if len(args) == 0 {
				for _, arg := range n.Args {
					args = append(args, typeOf(arg))
				}
			}
			for i, arg := range args {
				var param types.Type
				switch {
				case sig.Variadic() && i >= params.Len()-1 && !n.Ellipsis.IsValid():
					if slice, ok := params.At(params.Len() - 1).Type().(*types.Slice); ok {
						param = slice.Elem()
					}
				case i < params.Len():
					param = params.At(i).Type()
				}
				record(param, arg)
			}
		case *ast.AssignStmt:
			if n.Tok == token.ASSIGN && len(n.Lhs) == len(n.Rhs) {
				for i := range n.Lhs {
					record(typeOf(n.Lhs[i]), typeOf(n.Rhs[i]))
				}
			}
		case *ast.ValueSpec:
			if n.Type != nil && len(n.Names) == len(n.Values) {
				for i, name := range n.Names {
					if obj := info.Defs[name]; obj != nil {
						record(obj.Type(), typeOf(n.Values[i]))
					}
				}
			}
		case *ast.CompositeLit:
			litType := typeOf(n)
			if litType == nil {
				return true
			}
			switch u := litType.Underlying().(type) {
			case *types.Struct:
				for i, elt := range n.Elts {
					if kv, ok := elt.(*ast.KeyValueExpr); ok {
						if key, ok := kv.Key.(*ast.Ident); ok {
							if field, ok := info.Uses[key].(*types.Var); ok {
								record(field.Type(), typeOf(kv.Value))
							}
						}
						continue
					}
					if i < u.NumFields() {
						record(u.Field(i).Type(), typeOf(elt))
					}
				}
			case *types.Slice, *types.Array, *types.Map:
				var elemType, keyType types.Type
				switch c := u.(type) {
				case *types.Slice:
					elemType = c.Elem()
				case *types.Array:
					elemType = c.Elem()
				case *types.Map:
					elemType, keyType = c.Elem(), c.Key()
				}
				for _, elt := range n.Elts {
					if kv, ok := elt.(*ast.KeyValueExpr); ok {
						if keyType != nil {
							record(keyType, typeOf(kv.Key))
						}
						record(elemType, typeOf(kv.Value))
						continue
					}
					record(elemType, typeOf(elt))
				}
			}
		case *ast.SendStmt:
			if chanType := typeOf(n.Chan); chanType != nil {
				if ch, ok := chanType.Underlying().(*types.Chan); ok {
					record(ch.Elem(), typeOf(n.Value))
				}
			}
		}
		return true
	}
	ast.Inspect(file, visit)
}

// GetCrossPackageInterfaceImpls returns the conversions TranspileAll found,
// for the main package's generator.
func (pl *PackageLoader) GetCrossPackageInterfaceImpls() crossPackageInterfaceImplSet {
	return pl.crossPackageInterfaceImpls
}
