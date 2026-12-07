package main

import (
	"bytes"
	"fmt"
	"go/ast"
	"go/parser"
	"go/printer"
	"go/token"
	"go/types"
	"os"
	"sort"
	"strconv"
	"strings"

	"golang.org/x/tools/go/packages"
)

// The generic functions of slices, maps and cmp that the main package calls
// are copied into it from their Go source and written once per
// instantiation, as the program's own generics are (monomorphize.go).
//
// A Rust generic over E stores every E the same way, and the program stores
// an int, a string and a pointer in three different ways, so a translated
// slices.Index[[]*Task] did not line up with the caller's slice (DEV-180).
// A copy instantiated with *Task is ordinary code over a []*Task.
//
// Each package-level declaration a call reaches is copied under a prefix,
// __slices_Index for slices.Index, with the declarations it reaches in
// turn: pdqsortOrdered, its xorshift and the methods of xorshift, and
// cmp.Less from the cmp package. The calls in the main package are written
// as calls of the copies. An exported type, such as cmp.Ordered or
// iter.Seq, stays a reference to its package, which the copies import.
//
// The copies are appended to one file of the package, which is printed
// and parsed again so that their positions are inside it; comments of that
// file are dropped, as go/printer places a comment by position. The rewrite
// is all or nothing: when a copy has no body, when the main package has
// //go: directives, or when the result does not type-check or monomorphize,
// the program is left as it was and its calls use the stubs.

// stdlibGenericInlinePrefixes are the standard-library packages whose
// declarations are copied, with the prefix each copy's name gets.
var stdlibGenericInlinePrefixes = map[string]string{
	"slices": "__slices_",
	"maps":   "__maps_",
	"cmp":    "__cmp_",
	"sync":   "__sync_",
}

// stdlibGenericInlineOnlyGeneric are the packages of
// stdlibGenericInlinePrefixes whose generic functions alone are copied:
// sync's OnceValue and OnceValues are Go code over sync.Once, and each call
// gets its own result as the copy returns it, while the rest of sync is
// hand-written.
var stdlibGenericInlineOnlyGeneric = map[string]bool{
	"sync": true,
}

// stdlibGenericInlineOnlyGenericFuncs names the generic functions of the
// packages of stdlibGenericInlineOnlyGeneric. A program that calls none of
// them is translated as it was without the copies: importing sync for a
// Mutex does not load the program's packages again.
var stdlibGenericInlineOnlyGenericFuncs = map[string]map[string]bool{
	"sync": {"OnceValue": true, "OnceValues": true},
}

// filesCallStdlibGenericCopy reports whether files name one of the
// functions of stdlibGenericInlineOnlyGenericFuncs of the package at path,
// by the name each file imports it under.
func filesCallStdlibGenericCopy(files []*ast.File, path string) bool {
	funcs := stdlibGenericInlineOnlyGenericFuncs[path]
	for _, file := range files {
		names := map[string]bool{}
		for _, spec := range file.Imports {
			if strings.Trim(spec.Path.Value, `"`) != path {
				continue
			}
			name := importPathBase(path)
			if spec.Name != nil {
				name = spec.Name.Name
			}
			names[name] = true
		}
		if len(names) == 0 {
			continue
		}
		found := false
		ast.Inspect(file, func(n ast.Node) bool {
			if found {
				return false
			}
			if sel, ok := n.(*ast.SelectorExpr); ok {
				if x, ok := sel.X.(*ast.Ident); ok && names[x.Name] && funcs[sel.Sel.Name] {
					found = true
				}
			}
			return true
		})
		if found {
			return true
		}
	}
	return false
}

// stdlibGenericOverrides replace a declaration whose Go source cannot be
// translated. An override uses no package-level name of its package.
//
// slices.overlaps compares element addresses with unsafe pointer
// arithmetic; two windows of one array overlap when the first element of
// one is an element of the other, which &a[i] == &b[0] asks without
// unsafe. maps.Clone calls the runtime's maps.clone, which has no Go body;
// a copy made by ranging over the map has the same keys and values.
var stdlibGenericOverrides = map[string]string{
	"slices.overlaps": `func overlaps[E any](a, b []E) bool {
	if len(a) == 0 || len(b) == 0 {
		return false
	}
	for i := range a {
		if &a[i] == &b[0] {
			return true
		}
	}
	for i := range b {
		if &b[i] == &a[0] {
			return true
		}
	}
	return false
}`,
	"maps.Clone": `func Clone[M ~map[K]V, K comparable, V any](m M) M {
	if m == nil {
		return nil
	}
	r := make(M, len(m))
	for k, v := range m {
		r[k] = v
	}
	return r
}`,
}

func stdlibInlineDebugf(format string, args ...any) {
	if os.Getenv("GO2RUST_DEBUG_MONO") != "" {
		fmt.Fprintf(os.Stderr, "Note: stdlib generics not copied: "+format+"\n", args...)
	}
}

// stdlibInlineSource is a package whose declarations are copied.
type stdlibInlineSource struct {
	pkg     *packages.Package
	decls   map[types.Object]ast.Decl
	methods map[*types.TypeName][]*ast.FuncDecl
}

type stdlibInliner struct {
	// prefixes are the packages whose declarations are copied, with the
	// prefix each copy's name gets: slices, maps and cmp, and, unless
	// stdlibOnly, the program's other packages, whose generic functions
	// are copied (programGenericCopyPrefixes).
	prefixes      map[string]string
	program       map[string]bool
	copyableFuncs map[types.Object]bool

	fset      *token.FileSet
	mainInfo  *types.Info
	mainScope *types.Scope
	loaded    map[string]*packages.Package
	sources   map[string]*stdlibInlineSource

	target      *ast.File // the copy the declarations are appended to
	targetOrig  *ast.File // the file it is a copy of, which mainInfo covers
	targetNames map[string]bool
	imports     map[string]string // import path -> name in target
	newImports  []string

	queue  []types.Object
	queued map[types.Object]bool
	copied map[ast.Decl]bool
	decls  []ast.Decl
	err    error
}

// inlineStdlibGenerics returns the files of pkg with the generic functions
// of slices, maps and cmp it uses copied in, and the packages the copies
// import that pkg does not, by path. ok is false when there is nothing to
// copy or the copy does not apply.
func inlineStdlibGenerics(pkg *packages.Package, fset *token.FileSet, imp types.Importer) (files []*ast.File, deps map[string]*packages.Package, ok bool) {
	if files, deps, ok := inlineGenericCopies(pkg, fset, imp, false); ok {
		return files, deps, true
	}
	// A generic function of another package of the program that cannot be
	// copied leaves its calls as they were, and the copies of slices, maps
	// and cmp are still made.
	return inlineGenericCopies(pkg, fset, imp, true)
}

func inlineGenericCopies(pkg *packages.Package, fset *token.FileSet, imp types.Importer, stdlibOnly bool) (files []*ast.File, deps map[string]*packages.Package, ok bool) {
	if pkg == nil || pkg.TypesInfo == nil || pkg.Types == nil || len(pkg.Syntax) == 0 || os.Getenv("GO2RUST_GENERIC_RUST") == "1" {
		return nil, nil, false
	}
	loaded := loadedPackagesByPath(pkg)
	prefixes := map[string]string{}
	for path, prefix := range stdlibGenericInlinePrefixes {
		prefixes[path] = prefix
	}
	program := map[string]bool{}
	if !stdlibOnly {
		for path, prefix := range programGenericCopyPrefixes(pkg, loaded) {
			prefixes[path] = prefix
			program[path] = true
		}
	}
	in := &stdlibInliner{
		prefixes:  prefixes,
		program:   program,
		fset:      fset,
		mainInfo:  pkg.TypesInfo,
		mainScope: pkg.Types.Scope(),
		loaded:    loaded,
		sources:   map[string]*stdlibInlineSource{},
		imports:   map[string]string{},
		queued:    map[types.Object]bool{},
		copied:    map[ast.Decl]bool{},
	}

	// The file is printed again with no comments but its top-level
	// directives, so it is one with none if the package has one, and
	// otherwise one whose directives are all kept, as net/url's one file
	// with its //go:linkname is.
	targetIndex := -1
	for i, file := range pkg.Syntax {
		if !fileHasDirectiveComments(file) {
			targetIndex = i
			break
		}
	}
	for i, file := range pkg.Syntax {
		if targetIndex >= 0 {
			break
		}
		if _, ok := topLevelDirectiveComments(file); ok {
			targetIndex = i
		}
	}
	if targetIndex < 0 {
		stdlibInlineDebugf("every file has //go: directives that printing it again would lose")
		return nil, nil, false
	}
	// The file the copies go in is known before the calls are rewritten,
	// which ask whether a copy can name what it uses there.
	in.targetOrig = pkg.Syntax[targetIndex]
	in.targetNames = in.fileImportNames(in.targetOrig)

	// The calls of the main package.
	files = make([]*ast.File, len(pkg.Syntax))
	for i, file := range pkg.Syntax {
		files[i] = astCopier{rewrite: in.rewriteMainExpr}.copyNode(file).(*ast.File)
	}
	if len(in.queue) == 0 {
		return nil, nil, false
	}
	in.target = files[targetIndex]

	// The declarations the calls reach.
	for len(in.queue) > 0 && in.err == nil {
		obj := in.queue[0]
		in.queue = in.queue[1:]
		in.copyDeclOf(obj)
	}
	if in.err != nil {
		stdlibInlineDebugf("%v", in.err)
		return nil, nil, false
	}

	in.target.Decls = append(in.target.Decls, in.decls...)
	in.addImports()
	reparsed, ok := reparseGoFiles([]*ast.File{in.target}, fset, false)
	if !ok {
		return nil, nil, false
	}
	files[targetIndex] = reparsed[0]

	deps = map[string]*packages.Package{}
	for _, path := range in.newImports {
		dep := in.loaded[path]
		if dep == nil || dep.Types == nil {
			stdlibInlineDebugf("package %s is not loaded", path)
			return nil, nil, false
		}
		deps[path] = dep
	}
	checkImp := stdlibInlineImporter{base: imp, deps: deps}
	for attempt := 0; ; attempt++ {
		_, err := NewTypeInfoWithImporter(pkg.PkgPath, files, fset, checkImp)
		if err == nil {
			return files, deps, true
		}
		if attempt == 2 || !removeUnusedImports(files, err) {
			stdlibInlineDebugf("the copies do not type-check: %v", err)
			return nil, nil, false
		}
	}
}

// loadedPackagesByPath returns every package of the load graph under pkg.
func loadedPackagesByPath(pkg *packages.Package) map[string]*packages.Package {
	out := map[string]*packages.Package{}
	var visit func(*packages.Package)
	visit = func(p *packages.Package) {
		if p == nil || out[p.PkgPath] != nil {
			return
		}
		out[p.PkgPath] = p
		paths := make([]string, 0, len(p.Imports))
		for path := range p.Imports {
			paths = append(paths, path)
		}
		sort.Strings(paths)
		for _, path := range paths {
			visit(p.Imports[path])
		}
	}
	visit(pkg)
	return out
}

func (in *stdlibInliner) fail(format string, args ...any) {
	if in.err == nil {
		in.err = fmt.Errorf(format, args...)
	}
}

// rewriteMainExpr writes a call of slices.Index in the main package as a
// call of the copy __slices_Index.
func (in *stdlibInliner) rewriteMainExpr(e ast.Expr) (ast.Expr, bool) {
	sel, ok := e.(*ast.SelectorExpr)
	if !ok {
		return nil, false
	}
	pkgIdent, ok := sel.X.(*ast.Ident)
	if !ok {
		return nil, false
	}
	if _, ok := in.mainInfo.Uses[pkgIdent].(*types.PkgName); !ok {
		return nil, false
	}
	// util.Stack[int] of another package of the program: the generic
	// type is copied, with its methods, and the copy is instantiated here
	// as this package's own generic types are.
	if typeName, ok := in.mainInfo.Uses[sel.Sel].(*types.TypeName); ok && typeName.Pkg() != nil && in.program[typeName.Pkg().Path()] && isGenericTypeName(typeName) {
		if !in.copyable(typeName) {
			return nil, false
		}
		in.enqueue(typeName)
		return &ast.Ident{NamePos: sel.Sel.NamePos, Name: in.prefixes[typeName.Pkg().Path()] + typeName.Name()}, true
	}
	fn, ok := in.mainInfo.Uses[sel.Sel].(*types.Func)
	if !ok || fn.Pkg() == nil {
		return nil, false
	}
	prefix, ok := in.prefixes[fn.Pkg().Path()]
	if !ok || (in.program[fn.Pkg().Path()] && (!isGenericFunc(fn) || !in.copyable(fn))) {
		return nil, false
	}
	if stdlibGenericInlineOnlyGeneric[fn.Pkg().Path()] && (!isGenericFunc(fn) || !in.copyable(fn)) {
		return nil, false
	}
	in.enqueue(fn)
	return &ast.Ident{NamePos: sel.Sel.NamePos, Name: prefix + fn.Name()}, true
}

func (in *stdlibInliner) enqueue(obj types.Object) {
	if !in.queued[obj] {
		in.queued[obj] = true
		in.queue = append(in.queue, obj)
	}
}

// isPackageLevel reports whether obj is declared at the top level of its
// package.
func isPackageLevel(obj types.Object) bool {
	return obj != nil && obj.Pkg() != nil && obj.Pkg().Scope().Lookup(obj.Name()) == obj
}

// copiedAsReference reports whether a use of obj, of a package whose
// declarations are copied, stays a use of that package: an exported type
// is one the copies can name there.
func copiedAsReference(obj types.Object) bool {
	_, isType := obj.(*types.TypeName)
	return isType && obj.Exported()
}

func (in *stdlibInliner) source(path string) *stdlibInlineSource {
	if src, ok := in.sources[path]; ok {
		return src
	}
	pkg := in.loaded[path]
	if pkg == nil || pkg.TypesInfo == nil || len(pkg.Syntax) == 0 {
		in.fail("package %s has no syntax", path)
		in.sources[path] = nil
		return nil
	}
	src := &stdlibInlineSource{pkg: pkg, decls: map[types.Object]ast.Decl{}, methods: map[*types.TypeName][]*ast.FuncDecl{}}
	for _, file := range pkg.Syntax {
		for _, decl := range file.Decls {
			switch d := decl.(type) {
			case *ast.FuncDecl:
				if d.Recv == nil {
					if obj := pkg.TypesInfo.Defs[d.Name]; obj != nil {
						src.decls[obj] = d
					}
					continue
				}
				if fn, ok := pkg.TypesInfo.Defs[d.Name].(*types.Func); ok {
					if named := receiverNamed(fn); named != nil {
						src.methods[named.Obj()] = append(src.methods[named.Obj()], d)
					}
				}
			case *ast.GenDecl:
				for _, spec := range d.Specs {
					switch s := spec.(type) {
					case *ast.TypeSpec:
						if obj := pkg.TypesInfo.Defs[s.Name]; obj != nil {
							src.decls[obj] = d
						}
					case *ast.ValueSpec:
						for _, name := range s.Names {
							if obj := pkg.TypesInfo.Defs[name]; obj != nil {
								src.decls[obj] = d
							}
						}
					}
				}
			}
		}
	}
	in.sources[path] = src
	return src
}

func receiverNamed(fn *types.Func) *types.Named {
	sig, ok := fn.Type().(*types.Signature)
	if !ok || sig.Recv() == nil {
		return nil
	}
	t := sig.Recv().Type()
	if ptr, ok := t.(*types.Pointer); ok {
		t = ptr.Elem()
	}
	named, _ := t.(*types.Named)
	return named
}

// copyDeclOf copies the declaration of obj, and for a type its methods.
func (in *stdlibInliner) copyDeclOf(obj types.Object) {
	path := obj.Pkg().Path()
	prefix := in.prefixes[path]
	if override, ok := stdlibGenericOverrides[path+"."+obj.Name()]; ok {
		in.copyOverride(prefix, override)
		return
	}
	src := in.source(path)
	if src == nil {
		return
	}
	decl, ok := src.decls[obj]
	if !ok {
		in.fail("%s.%s has no declaration", path, obj.Name())
		return
	}
	in.copySourceDecl(src, decl)
	if typeName, ok := obj.(*types.TypeName); ok {
		if in.program[path] && isGenericTypeName(typeName) {
			genericCopyTypeOrigins[prefix+typeName.Name()] = [2]string{typeName.Pkg().Name(), typeName.Name()}
		}
		for _, method := range src.methods[typeName] {
			in.copySourceDecl(src, method)
		}
	}
}

func (in *stdlibInliner) copySourceDecl(src *stdlibInlineSource, decl ast.Decl) {
	if in.copied[decl] {
		return
	}
	in.copied[decl] = true
	if fn, ok := decl.(*ast.FuncDecl); ok && fn.Body == nil {
		in.fail("%s.%s has no Go body", src.pkg.PkgPath, fn.Name.Name)
		return
	}
	info := src.pkg.TypesInfo
	c := astCopier{
		rewrite: func(e ast.Expr) (ast.Expr, bool) { return in.rewriteSourceExpr(info, e) },
		ident: func(id *ast.Ident) (*ast.Ident, bool) {
			obj := info.Defs[id]
			if !isPackageLevel(obj) {
				return nil, false
			}
			prefix, ok := in.prefixes[obj.Pkg().Path()]
			if !ok {
				return nil, false
			}
			return &ast.Ident{NamePos: id.NamePos, Name: prefix + id.Name}, true
		},
	}
	copied := c.copyNode(decl).(ast.Decl)
	switch d := copied.(type) {
	case *ast.FuncDecl:
		d.Doc = nil
	case *ast.GenDecl:
		d.Doc = nil
	}
	in.decls = append(in.decls, copied)
}

func (in *stdlibInliner) copyOverride(prefix, override string) {
	file, err := parser.ParseFile(in.fset, "go2rust_stdlib_override.go", "package p\n\n"+override+"\n", parser.SkipObjectResolution)
	if err != nil || len(file.Decls) != 1 {
		in.fail("override does not parse: %v", err)
		return
	}
	fn, ok := file.Decls[0].(*ast.FuncDecl)
	if !ok {
		in.fail("override is not a function")
		return
	}
	fn.Name = &ast.Ident{NamePos: fn.Name.NamePos, Name: prefix + fn.Name.Name}
	in.decls = append(in.decls, fn)
}

// rewriteSourceExpr writes a use of a package-level declaration in a copy:
// the name of its copy, or a reference to its package by the name the
// target file imports it by.
func (in *stdlibInliner) rewriteSourceExpr(info *types.Info, e ast.Expr) (ast.Expr, bool) {
	switch x := e.(type) {
	case *ast.Ident:
		return in.reference(info.Uses[x], x)
	case *ast.SelectorExpr:
		pkgIdent, ok := x.X.(*ast.Ident)
		if !ok {
			return nil, false
		}
		if _, ok := info.Uses[pkgIdent].(*types.PkgName); !ok {
			return nil, false
		}
		obj := info.Uses[x.Sel]
		if !isPackageLevel(obj) {
			in.fail("%s.%s is not a package-level declaration", pkgIdent.Name, x.Sel.Name)
			return nil, false
		}
		return in.reference(obj, x.Sel)
	}
	return nil, false
}

func (in *stdlibInliner) reference(obj types.Object, at *ast.Ident) (ast.Expr, bool) {
	if !isPackageLevel(obj) {
		return nil, false
	}
	if in.program[obj.Pkg().Path()] {
		return in.programReference(obj, at)
	}
	if prefix, ok := in.prefixes[obj.Pkg().Path()]; ok && !copiedAsReference(obj) {
		in.enqueue(obj)
		return &ast.Ident{NamePos: at.NamePos, Name: prefix + obj.Name()}, true
	}
	name := in.importName(obj.Pkg())
	return &ast.SelectorExpr{X: &ast.Ident{NamePos: at.NamePos, Name: name}, Sel: &ast.Ident{NamePos: at.NamePos, Name: obj.Name()}}, true
}

// programReference writes a use, in a copy, of a package-level declaration
// of another package of the program. A generic function is copied too, and
// so is an unexported function, type or constant, which the copy cannot
// name in its package; anything else exported is a use of that package. A
// variable is the package's own: its copy would be a second variable, so an
// unexported one stops the copy.
func (in *stdlibInliner) programReference(obj types.Object, at *ast.Ident) (ast.Expr, bool) {
	fn, isFunc := obj.(*types.Func)
	copied := isFunc && isGenericFunc(fn)
	// A generic type is copied as a generic function is: the copy of
	// NewStack[T] returns the copy of Stack[T].
	if typeName, ok := obj.(*types.TypeName); ok && isGenericTypeName(typeName) {
		copied = true
	}
	if !copied && !obj.Exported() {
		if _, isVar := obj.(*types.Var); isVar {
			in.fail("%s.%s is a variable of its package", obj.Pkg().Path(), obj.Name())
			return nil, false
		}
		copied = true
	}
	if copied {
		in.enqueue(obj)
		return &ast.Ident{NamePos: at.NamePos, Name: in.prefixes[obj.Pkg().Path()] + obj.Name()}, true
	}
	name := in.importName(obj.Pkg())
	return &ast.SelectorExpr{X: &ast.Ident{NamePos: at.NamePos, Name: name}, Sel: &ast.Ident{NamePos: at.NamePos, Name: obj.Name()}}, true
}

// copyable reports whether fn, a generic function of another package of
// the program, can be copied: a copy of it and of what it reaches is made
// and thrown away. A function the copy stops at, one that reads a variable
// of its package, keeps its call, and the other calls are still copied.
func (in *stdlibInliner) copyable(fn types.Object) bool {
	if ok, seen := in.copyableFuncs[fn]; seen {
		return ok
	}
	dry := &stdlibInliner{
		prefixes:    in.prefixes,
		program:     in.program,
		fset:        in.fset,
		mainInfo:    in.mainInfo,
		mainScope:   in.mainScope,
		loaded:      in.loaded,
		sources:     in.sources,
		target:      in.target,
		targetOrig:  in.targetOrig,
		targetNames: map[string]bool{},
		imports:     map[string]string{},
		queued:      map[types.Object]bool{},
		copied:      map[ast.Decl]bool{},
	}
	for name := range in.targetNames {
		dry.targetNames[name] = true
	}
	for path, name := range in.imports {
		dry.imports[path] = name
	}
	dry.enqueue(fn)
	for len(dry.queue) > 0 && dry.err == nil {
		obj := dry.queue[0]
		dry.queue = dry.queue[1:]
		dry.copyDeclOf(obj)
	}
	if in.copyableFuncs == nil {
		in.copyableFuncs = map[types.Object]bool{}
	}
	in.copyableFuncs[fn] = dry.err == nil
	if dry.err != nil {
		stdlibInlineDebugf("%s.%s keeps its call: %v", fn.Pkg().Path(), fn.Name(), dry.err)
	}
	return dry.err == nil
}

func isGenericFunc(fn *types.Func) bool {
	sig, ok := fn.Type().(*types.Signature)
	return ok && sig.TypeParams().Len() > 0
}

// isGenericTypeName reports whether typeName declares a generic type,
// type Stack[T any] struct{ ... }.
func isGenericTypeName(typeName *types.TypeName) bool {
	if typeName == nil || typeName.IsAlias() {
		return false
	}
	named, ok := typeName.Type().(*types.Named)
	return ok && named.TypeParams().Len() > 0
}

// genericCopyPrefixes holds every prefix a copy's name has been given in
// this process: the standard library's and those of the program's packages.
var genericCopyPrefixes = map[string]bool{"__slices_": true, "__maps_": true, "__cmp_": true, "__sync_": true}

// programGenericCopyPrefixes names a prefix for each package of the program
// under pkg other than pkg, whose generic functions pkg's calls copy: the
// package's name, __inv_ for example.inv, and a number after it when two
// packages, or a package and slices, maps or cmp, have one name.
func programGenericCopyPrefixes(pkg *packages.Package, loaded map[string]*packages.Package) map[string]string {
	paths := make([]string, 0, len(loaded))
	for path, dep := range loaded {
		if dep == pkg || dep == nil || dep.Types == nil || dep.Name == "main" || isStdlibPackage(path) {
			continue
		}
		paths = append(paths, path)
	}
	sort.Strings(paths)
	used := map[string]bool{}
	for _, prefix := range stdlibGenericInlinePrefixes {
		used[prefix] = true
	}
	out := map[string]string{}
	for _, path := range paths {
		base := "__" + loaded[path].Name
		prefix := base + "_"
		for n := 2; used[prefix]; n++ {
			prefix = base + strconv.Itoa(n) + "_"
		}
		used[prefix] = true
		out[path] = prefix
		genericCopyPrefixes[prefix] = true
	}
	return out
}

// isGenericCopyName reports whether name is a copy's: it has the prefix of
// a package whose declarations are copied.
func isGenericCopyName(name string) bool {
	for prefix := range genericCopyPrefixes {
		if strings.HasPrefix(name, prefix) {
			return true
		}
	}
	return false
}

// fileImportNames returns the names file imports packages by.
func (in *stdlibInliner) fileImportNames(file *ast.File) map[string]bool {
	names := map[string]bool{}
	for _, spec := range file.Imports {
		if name := in.importSpecName(spec); name != "" {
			names[name] = true
		}
	}
	return names
}

func (in *stdlibInliner) importSpecName(spec *ast.ImportSpec) string {
	if spec.Name != nil {
		return spec.Name.Name
	}
	if pkgName, ok := in.mainInfo.Implicits[spec].(*types.PkgName); ok {
		return pkgName.Name()
	}
	return ""
}

// importName returns the name the target file imports pkg by, and records
// a new import when it does not import pkg yet.
func (in *stdlibInliner) importName(pkg *types.Package) string {
	if name, ok := in.imports[pkg.Path()]; ok {
		return name
	}
	for _, spec := range in.targetOrig.Imports {
		path, err := strconv.Unquote(spec.Path.Value)
		if err != nil || path != pkg.Path() {
			continue
		}
		if name := in.importSpecName(spec); name != "" && name != "_" && name != "." {
			in.imports[pkg.Path()] = name
			return name
		}
	}
	name := pkg.Name()
	for n := 2; in.targetNames[name] || in.mainScope.Lookup(name) != nil; n++ {
		name = "__go2rust_" + pkg.Name()
		if n > 2 {
			name += strconv.Itoa(n)
		}
	}
	in.targetNames[name] = true
	in.imports[pkg.Path()] = name
	in.newImports = append(in.newImports, pkg.Path())
	return name
}

// addImports adds the target file's new imports to its import declaration.
func (in *stdlibInliner) addImports() {
	if len(in.newImports) == 0 {
		return
	}
	sort.Strings(in.newImports)
	var specs []ast.Spec
	for _, path := range in.newImports {
		spec := &ast.ImportSpec{Path: &ast.BasicLit{Kind: token.STRING, Value: strconv.Quote(path)}}
		if name := in.imports[path]; name != importPathBase(path) {
			spec.Name = ast.NewIdent(name)
		}
		specs = append(specs, spec)
		in.target.Imports = append(in.target.Imports, spec)
	}
	decl := &ast.GenDecl{Tok: token.IMPORT, Lparen: 1, Specs: specs, Rparen: 1}
	// After the file's own imports, which come first in a Go file.
	at := 0
	for at < len(in.target.Decls) {
		if gen, ok := in.target.Decls[at].(*ast.GenDecl); !ok || gen.Tok != token.IMPORT {
			break
		}
		at++
	}
	in.target.Decls = append(in.target.Decls[:at], append([]ast.Decl{decl}, in.target.Decls[at:]...)...)
}

// filesImportPath reports whether one of files imports path.
func filesImportPath(files []*ast.File, path string) bool {
	quoted := strconv.Quote(path)
	for _, file := range files {
		for _, spec := range file.Imports {
			if spec.Path != nil && spec.Path.Value == quoted {
				return true
			}
		}
	}
	return false
}

func importPathBase(path string) string {
	if i := strings.LastIndex(path, "/"); i >= 0 {
		return path[i+1:]
	}
	return path
}

// stdlibInlineImporter resolves the packages the copies import, which the
// project's importer has not collected, to the packages loaded with the
// program, so their types are the ones the program's packages use.
type stdlibInlineImporter struct {
	base types.Importer
	deps map[string]*packages.Package
}

func (i stdlibInlineImporter) Import(path string) (*types.Package, error) {
	if pi, ok := i.base.(*projectImporter); ok && pi.pl != nil {
		if pkg, ok := pi.pl.allPackages[path]; ok && pkg != nil && pkg.Types != nil {
			return pkg.Types, nil
		}
	}
	if dep, ok := i.deps[path]; ok && dep.Types != nil {
		return dep.Types, nil
	}
	return i.base.Import(path)
}

// stdlibPackagesWithGenericCopies returns the source of each file, by path,
// of the packages under main other than main that call slices, maps or cmp,
// rewritten with copies of what they call (DEV-223): the program's other
// packages, and the standard-library packages translated from source.
// sort.Ints calls slices.Sort, which as a Rust generic over the stub did not
// compile, and neither did a call of slices.Sorted in a package of the
// program's own. Only the copies are written once per instantiation: a
// package keeps its own generics, for its importers to instantiate. A
// package the rewrite does not apply to is left out.
func stdlibPackagesWithGenericCopies(main *packages.Package) map[string][]byte {
	if os.Getenv("GO2RUST_GENERIC_RUST") == "1" {
		return nil
	}
	loaded := loadedPackagesByPath(main)
	selected := sourceStdlibSelection(main)
	paths := make([]string, 0, len(loaded))
	for path, pkg := range loaded {
		if pkg == main || (isStdlibPackage(path) && !selected[path]) {
			continue
		}
		if _, copied := stdlibGenericInlinePrefixes[path]; copied {
			continue
		}
		_, slices := pkg.Imports["slices"]
		_, maps := pkg.Imports["maps"]
		_, cmp := pkg.Imports["cmp"]
		if slices || maps || cmp || (!isStdlibPackage(path) && (importsProgramPackage(pkg) || packageDeclaresGenericFuncs(pkg))) {
			paths = append(paths, path)
		}
	}
	sort.Strings(paths)
	isCopy := isGenericCopyName
	out := map[string][]byte{}
	for _, path := range paths {
		pkg := loaded[path]
		imp := loadedPackagesImporter{loaded: loaded}
		var files []*ast.File
		ownGenerics := false
		var ownFuncs map[string]bool
		for _, attempt := range genericCopyAttempts(pkg, loaded) {
			inlined, deps, ok := inlineGenericCopies(pkg, pkg.Fset, imp, attempt.stdlibOnly)
			if !ok {
				if !attempt.own {
					continue
				}
				inlined, deps = pkg.Syntax, nil
			}
			checkImp := stdlibInlineImporter{base: imp, deps: deps}
			instantiate := isCopy
			if attempt.own {
				instantiate = func(name string) bool { return isCopy(name) || attempt.ownFuncs[name] }
			}
			if files, ok = monomorphizeGenericsMatching(pkg.PkgPath, inlined, pkg.Fset, checkImp, instantiate); ok && attempt.own {
				files, ok = keepGenericOriginalsForCopies(pkg, files, checkImp, attempt.ownFuncs)
			}
			if ok {
				ownGenerics = attempt.own
				ownFuncs = attempt.ownFuncs
				break
			}
			files = nil
			stdlibInlineDebugf("%s: the copies do not monomorphize", path)
		}
		if files == nil {
			continue
		}
		if ownGenerics {
			genericOriginalsOnlyForCopies[pkg.PkgPath] = ownFuncs
		}
		sources := map[string][]byte{}
		for i, file := range files {
			if i >= len(pkg.Syntax) || i >= len(pkg.CompiledGoFiles) || (!ownGenerics && !fileCallsCopies(file)) {
				continue
			}
			if _, ok := topLevelDirectiveComments(pkg.Syntax[i]); !ok {
				sources = nil
				break
			}
			var buf bytes.Buffer
			// The file keeps its build constraint, the one comment
			// that decides which files are in the package.
			for _, group := range pkg.Syntax[i].Comments {
				if group.End() >= pkg.Syntax[i].Package {
					break
				}
				for _, comment := range group.List {
					if strings.HasPrefix(comment.Text, "//go:build") || strings.HasPrefix(comment.Text, "// +build") {
						buf.WriteString(comment.Text)
						buf.WriteString("\n")
					}
				}
			}
			if buf.Len() > 0 {
				buf.WriteString("\n")
			}
			file.Comments, _ = topLevelDirectiveComments(file)
			cfg := printer.Config{Mode: printer.UseSpaces | printer.TabIndent, Tabwidth: 8}
			if err := cfg.Fprint(&buf, pkg.Fset, file); err != nil {
				sources = nil
				break
			}
			sources[pkg.CompiledGoFiles[i]] = buf.Bytes()
		}
		for name, content := range sources {
			out[name] = content
		}
	}
	return out
}

// genericOriginalsOnlyForCopies holds, for the program's packages other
// than main, the generic functions written once per instantiation. Each
// keeps its Go declaration, from which the package's importers copy it, and
// no Rust is written for that declaration.
var genericOriginalsOnlyForCopies = map[string]map[string]bool{}

// genericOriginalKeptForCopies reports whether obj is the generic function
// of such a package.
func genericOriginalKeptForCopies(obj types.Object) bool {
	if typeName, ok := obj.(*types.TypeName); ok {
		// A generic type written once per instantiation, kept for its
		// importers as a generic function is.
		return typeName.Pkg() != nil && isGenericTypeName(typeName) && genericOriginalsOnlyForCopies[typeName.Pkg().Path()][typeName.Name()]
	}
	fn, ok := obj.(*types.Func)
	if !ok || fn.Pkg() == nil {
		return false
	}
	sig, ok := fn.Type().(*types.Signature)
	if !ok {
		return false
	}
	if sig.Recv() != nil {
		// A method of such a type.
		named := receiverNamed(fn)
		return named != nil && named.Obj() != nil && genericOriginalKeptForCopies(named.Obj())
	}
	return genericOriginalsOnlyForCopies[fn.Pkg().Path()][fn.Name()] && sig.TypeParams().Len() > 0
}

type genericCopyAttempt struct {
	stdlibOnly bool
	own        bool
	ownFuncs   map[string]bool
}

// genericCopyAttempts are the rewrites tried for pkg, in order, until one
// applies. A package of the program also writes its own generic functions
// once per instantiation, as main does: as Rust generics they need not
// build (DEV-69). An exported one that an importer cannot copy stays
// generic, since the importer's call is one of the generic, and so does
// each generic function it reaches.
func genericCopyAttempts(pkg *packages.Package, loaded map[string]*packages.Package) []genericCopyAttempt {
	var attempts []genericCopyAttempt
	if !isStdlibPackage(pkg.PkgPath) {
		if funcs := ownGenericFuncsToInstantiate(pkg, loaded); len(funcs) > 0 {
			attempts = append(attempts,
				genericCopyAttempt{stdlibOnly: false, own: true, ownFuncs: funcs},
				genericCopyAttempt{stdlibOnly: true, own: true, ownFuncs: funcs})
		}
	}
	return append(attempts, genericCopyAttempt{stdlibOnly: false}, genericCopyAttempt{stdlibOnly: true})
}

// ownGenericFuncsToInstantiate returns the names of pkg's generic
// functions other than those that stay generic.
func ownGenericFuncsToInstantiate(pkg *packages.Package, loaded map[string]*packages.Package) map[string]bool {
	prefixes := map[string]string{}
	for path, prefix := range stdlibGenericInlinePrefixes {
		prefixes[path] = prefix
	}
	program := map[string]bool{}
	for path, prefix := range programGenericCopyPrefixes(pkg, loaded) {
		prefixes[path] = prefix
		program[path] = true
	}
	prefixes[pkg.PkgPath] = "__go2rust_own_"
	program[pkg.PkgPath] = true
	in := &stdlibInliner{
		prefixes:    prefixes,
		program:     program,
		fset:        pkg.Fset,
		mainInfo:    &types.Info{Implicits: map[ast.Node]types.Object{}},
		mainScope:   types.NewScope(nil, token.NoPos, token.NoPos, ""),
		loaded:      loaded,
		sources:     map[string]*stdlibInlineSource{},
		targetOrig:  &ast.File{Name: ast.NewIdent("p")},
		targetNames: map[string]bool{},
		imports:     map[string]string{},
	}
	decls := map[*types.Func]*ast.FuncDecl{}
	for _, file := range pkg.Syntax {
		for _, decl := range file.Decls {
			fd, ok := decl.(*ast.FuncDecl)
			if !ok || fd.Recv != nil || fd.Type.TypeParams == nil || len(fd.Type.TypeParams.List) == 0 {
				continue
			}
			if fn, ok := pkg.TypesInfo.Defs[fd.Name].(*types.Func); ok {
				decls[fn] = fd
			}
		}
	}
	generic := map[*types.Func]bool{}
	var keep func(fn *types.Func)
	keep = func(fn *types.Func) {
		if generic[fn] {
			return
		}
		generic[fn] = true
		ast.Inspect(decls[fn], func(n ast.Node) bool {
			if id, ok := n.(*ast.Ident); ok {
				if used, ok := pkg.TypesInfo.Uses[id].(*types.Func); ok && decls[used] != nil {
					keep(used)
				}
			}
			return true
		})
	}
	for fn := range decls {
		if fn.Exported() && !in.copyable(fn) {
			keep(fn)
		}
	}
	funcs := map[string]bool{}
	for fn := range decls {
		if !generic[fn] {
			funcs[fn.Name()] = true
		}
	}
	// The package's generic types are written once per instantiation too,
	// and its importers copy them, unless an importer cannot copy one or a
	// generic function that stays generic uses it.
	typeSpecs := map[*types.TypeName]bool{}
	for _, file := range pkg.Syntax {
		for _, decl := range file.Decls {
			gd, ok := decl.(*ast.GenDecl)
			if !ok || gd.Tok != token.TYPE {
				continue
			}
			for _, spec := range gd.Specs {
				ts, ok := spec.(*ast.TypeSpec)
				if !ok || ts.TypeParams == nil || len(ts.TypeParams.List) == 0 {
					continue
				}
				if typeName, ok := pkg.TypesInfo.Defs[ts.Name].(*types.TypeName); ok && isGenericTypeName(typeName) {
					typeSpecs[typeName] = true
				}
			}
		}
	}
	keptTypes := map[*types.TypeName]bool{}
	for fn := range generic {
		ast.Inspect(decls[fn], func(n ast.Node) bool {
			if id, ok := n.(*ast.Ident); ok {
				if used, ok := pkg.TypesInfo.Uses[id].(*types.TypeName); ok && typeSpecs[used] {
					keptTypes[used] = true
				}
			}
			return true
		})
	}
	for typeName := range typeSpecs {
		if keptTypes[typeName] || (typeName.Exported() && !in.copyable(typeName)) {
			continue
		}
		funcs[typeName.Name()] = true
	}
	return funcs
}

// keepGenericOriginalsForCopies adds to files, the package's files with its
// generic functions written once per instantiation, the generic functions'
// own declarations again, for its importers to type-check against and copy.
func keepGenericOriginalsForCopies(pkg *packages.Package, files []*ast.File, imp types.Importer, instantiated map[string]bool) ([]*ast.File, bool) {
	out := make([]*ast.File, len(files))
	for i, file := range files {
		copied := *file
		copied.Decls = append([]ast.Decl(nil), file.Decls...)
		if i < len(pkg.Syntax) {
			// An import that only the generic functions used is gone from
			// the instantiated file; they use it again.
			present := map[string]bool{}
			for _, spec := range copied.Imports {
				present[spec.Path.Value] = true
			}
			var missing []ast.Spec
			for _, spec := range pkg.Syntax[i].Imports {
				if !present[spec.Path.Value] {
					spec := astCopier{}.copyNode(spec).(*ast.ImportSpec)
					missing = append(missing, spec)
					copied.Imports = append(copied.Imports, spec)
				}
			}
			if len(missing) > 0 {
				copied.Decls = append([]ast.Decl{&ast.GenDecl{Tok: token.IMPORT, Lparen: 1, Specs: missing, Rparen: 1}}, copied.Decls...)
			}
			for _, decl := range pkg.Syntax[i].Decls {
				if fd, ok := decl.(*ast.FuncDecl); ok && fd.Recv == nil && instantiated[fd.Name.Name] {
					copied.Decls = append(copied.Decls, astCopier{}.copyNode(fd).(ast.Decl))
				}
				// A generic type written once per instantiation, and its
				// methods, for its importers to copy.
				if fd, ok := decl.(*ast.FuncDecl); ok && fd.Recv != nil && instantiated[genericReceiverTypeName(fd)] {
					copied.Decls = append(copied.Decls, astCopier{}.copyNode(fd).(ast.Decl))
				}
				if gd, ok := decl.(*ast.GenDecl); ok && gd.Tok == token.TYPE {
					var specs []ast.Spec
					for _, spec := range gd.Specs {
						if ts, ok := spec.(*ast.TypeSpec); ok && ts.TypeParams != nil && len(ts.TypeParams.List) > 0 && instantiated[ts.Name.Name] {
							specs = append(specs, astCopier{}.copyNode(ts).(ast.Spec))
						}
					}
					if len(specs) > 0 {
						copied.Decls = append(copied.Decls, &ast.GenDecl{Tok: token.TYPE, Lparen: 1, Specs: specs, Rparen: 1})
					}
				}
			}
		}
		out[i] = &copied
	}
	if _, err := NewTypeInfoWithImporter(pkg.PkgPath, out, pkg.Fset, imp); err != nil {
		stdlibInlineDebugf("%s: the generic functions do not type-check beside their instances: %v", pkg.PkgPath, err)
		return nil, false
	}
	return out, true
}

// genericReceiverTypeName is the name of the generic type a method of one
// is declared on, Stack of func (s *Stack[T]) Push(v T), or "".
func genericReceiverTypeName(fd *ast.FuncDecl) string {
	if fd.Recv == nil || len(fd.Recv.List) != 1 {
		return ""
	}
	recv := fd.Recv.List[0].Type
	if star, ok := recv.(*ast.StarExpr); ok {
		recv = star.X
	}
	switch r := recv.(type) {
	case *ast.IndexExpr:
		if id, ok := r.X.(*ast.Ident); ok {
			return id.Name
		}
	case *ast.IndexListExpr:
		if id, ok := r.X.(*ast.Ident); ok {
			return id.Name
		}
	}
	return ""
}

func packageDeclaresGenericFuncs(pkg *packages.Package) bool {
	for _, file := range pkg.Syntax {
		for _, decl := range file.Decls {
			if fd, ok := decl.(*ast.FuncDecl); ok && fd.Recv == nil && fd.Type.TypeParams != nil && len(fd.Type.TypeParams.List) > 0 {
				return true
			}
			// A generic type is written once per instantiation too.
			if gd, ok := decl.(*ast.GenDecl); ok && gd.Tok == token.TYPE {
				for _, spec := range gd.Specs {
					if ts, ok := spec.(*ast.TypeSpec); ok && ts.TypeParams != nil && len(ts.TypeParams.List) > 0 {
						return true
					}
				}
			}
		}
	}
	return false
}

// importsProgramPackage reports whether pkg imports another package of the
// program, whose generic functions its calls may copy.
func importsProgramPackage(pkg *packages.Package) bool {
	for path := range pkg.Imports {
		if !isStdlibPackage(path) {
			return true
		}
	}
	return false
}

// sourceStdlibSelection lists the standard-library packages under main that
// collectAllPackagesFrom translates from source: those the default list or
// GO2RUST_SOURCE_STDLIB_PACKAGES selects, and the imports, at any depth, of
// one whose pattern ends in +deps.
func sourceStdlibSelection(main *packages.Package) map[string]bool {
	patterns := os.Getenv(sourceStdlibPackagesEnv)
	selected := map[string]bool{}
	expanded := map[string]bool{}
	stored := map[string]bool{}
	var visit func(pkg *packages.Package, path string, force bool)
	visit = func(pkg *packages.Package, path string, force bool) {
		if pkg == nil {
			return
		}
		isStdlib := isStdlibPackage(path)
		isSource := isStdlib && isSourceTranspilableStdlibPackage(path) && (force || selected[path] || shouldTranspileStdlibPackage(path))
		expand := isSource && (force || expanded[path] || sourceStdlibPackagePatternExpandsDeps(path, patterns))
		forceImport := func(importPath string) bool {
			return expand && isStdlibPackage(importPath) && isSourceTranspilableStdlibPackage(importPath)
		}
		if stored[path] {
			if expand && !expanded[path] {
				expanded[path] = true
				for importPath, imp := range pkg.Imports {
					visit(imp, importPath, forceImport(importPath))
				}
			}
			return
		}
		if pkg != main && isStdlib && !isSource {
			return
		}
		stored[path] = true
		if isSource {
			selected[path] = true
		}
		if expand {
			expanded[path] = true
		}
		for importPath, imp := range pkg.Imports {
			visit(imp, importPath, forceImport(importPath))
		}
	}
	visit(main, main.PkgPath, false)
	return selected
}

// fileCallsCopies reports whether file declares or calls a copy.
func fileCallsCopies(file *ast.File) bool {
	found := false
	ast.Inspect(file, func(n ast.Node) bool {
		if ident, ok := n.(*ast.Ident); ok && !found && isGenericCopyName(ident.Name) {
			found = true
		}
		return !found
	})
	return found
}

// loadedPackagesImporter resolves imports to the packages of one load.
type loadedPackagesImporter struct {
	loaded map[string]*packages.Package
}

func (i loadedPackagesImporter) Import(path string) (*types.Package, error) {
	if pkg, ok := i.loaded[path]; ok && pkg.Types != nil {
		return pkg.Types, nil
	}
	return nil, fmt.Errorf("package %q is not loaded", path)
}

// packagesHaveErrors reports whether a package of the load under main whose
// files were rewritten has errors.
func packagesHaveErrors(main *packages.Package, rewritten map[string][]byte) bool {
	for _, pkg := range loadedPackagesByPath(main) {
		for _, name := range pkg.CompiledGoFiles {
			if _, ok := rewritten[name]; ok && len(pkg.Errors) > 0 {
				return true
			}
		}
	}
	return false
}
