package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"maps"
	"regexp"
	"slices"
	"sort"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/facts"
	"go2rust/rules"
)

var calledByTheRuntime = map[string][]string{
	"reflect.makeFuncStub": {"reflect.Value.assignTo"},
}

type declared struct {
	pkg  *packages.Package
	node ast.Node
}

type sourcePlace struct {
	file   string
	offset int
}

type reachedSet struct {
	packages      map[string]*packages.Package
	declarations  map[types.Object]declared
	linked        map[string][]string
	objects       map[types.Object]bool
	declsKept     map[ast.Node]bool
	repeats       map[*ast.ValueSpec]*ast.ValueSpec
	calledByName  map[string][]*types.Signature
	waiting       map[string][]*types.Func
	everyExported bool
	usesMaps      bool
	opensFiles    bool
	adapted       bool
	exported      []*types.Func
	next          []func()
	lineUsers     map[string]bool
	namesMethods  map[string]bool
}

func declarationsOf(pkgs []*packages.Package) *reachedSet {
	r := &reachedSet{
		packages:     map[string]*packages.Package{},
		declarations: map[types.Object]declared{},
		linked:       maps.Clone(calledByTheRuntime),
		objects:      map[types.Object]bool{},
		declsKept:    map[ast.Node]bool{},
		repeats:      map[*ast.ValueSpec]*ast.ValueSpec{},
		calledByName: map[string][]*types.Signature{},
		waiting:      map[string][]*types.Func{},
		lineUsers:    map[string]bool{},
	}
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		r.packages[p.PkgPath] = p
		r.declare(p)
	})
	return r
}

func placeOf(p *packages.Package, node ast.Node) sourcePlace {
	at := p.Fset.PositionFor(node.Pos(), false)
	return sourcePlace{at.Filename, at.Offset}
}

func (r *reachedSet) places() map[sourcePlace]bool {
	kept := map[sourcePlace]bool{}
	for _, d := range r.declarations {
		if r.declsKept[d.node] {
			kept[placeOf(d.pkg, d.node)] = true
		}
	}
	return kept
}

func (r *reachedSet) packagesKept(kept map[sourcePlace]bool) map[string]bool {
	written := map[string]bool{}
	for _, d := range r.declarations {
		if kept[placeOf(d.pkg, d.node)] {
			written[d.pkg.PkgPath] = true
		}
	}
	return written
}

func reachedFrom(roots, unstarted []*packages.Package, wholly func(*packages.Package) bool, adapters map[string]runtimeAdapter, called map[string]string, byTests *reachedSet) *reachedSet {
	r := declarationsOf(slices.Concat(roots, unstarted))
	var all []*packages.Package
	var standardFiles []*types.Var
	packages.Visit(roots, translatesImports, func(p *packages.Package) {
		if !rules.NativePackage(p.PkgPath) {
			all = append(all, p)
		}
	})
	for _, method := range []string{"Error", "String"} {
		text := types.NewVar(token.NoPos, nil, "", types.Typ[types.String])
		r.called(method, types.NewSignatureType(nil, nil, nil, nil, types.NewTuple(text), false))
	}
	for _, p := range all {
		if wholly(p) {
			for _, f := range p.Syntax {
				for _, d := range f.Decls {
					r.whole(p, d)
				}
			}
			continue
		}
		if !initServesFew(p.PkgPath) {
			r.started(p)
		}
		for _, i := range initOrder(p) {
			if !quiet(i.Rhs, p.TypesInfo) {
				for _, v := range i.Lhs {
					r.object(v)
				}
			} else if callsNewFile(i.Rhs, p.TypesInfo) {
				standardFiles = append(standardFiles, i.Lhs...)
			}
		}
	}
	for path, name := range called {
		if p := r.packages[path]; p != nil {
			r.object(p.Types.Scope().Lookup(name))
		}
	}
	if byTests != nil {
		r.usesMaps, r.opensFiles = byTests.usesMaps, byTests.opensFiles
		kept := byTests.places()
		for o, d := range r.declarations {
			if o != nil && kept[placeOf(d.pkg, d.node)] {
				r.object(o)
			}
		}
	}
	for {
		for len(r.next) > 0 {
			step := r.next[len(r.next)-1]
			r.next = r.next[:len(r.next)-1]
			step()
		}
		if r.opensFiles && len(standardFiles) > 0 {
			for _, v := range standardFiles {
				r.object(v)
			}
			standardFiles = nil
			continue
		}
		if !r.usesMaps || r.adapted {
			return r
		}
		r.adapted = true
		for path, adapter := range adapters {
			if p := r.packages[path]; p != nil {
				r.namedIn(adapter.text, p)
			}
		}
	}
}

func (r *reachedSet) started(p *packages.Package) {
	for _, fd := range initFunctions(p) {
		r.keep(p, fd)
	}
}

func runtimeUsesMaps(o types.Object) bool {
	switch o.Pkg().Path() {
	case "hash/maphash", "internal/runtime/maps":
		return true
	case "internal/sync":
		return o.Name() == "HashTrieMap"
	case "sync":
		return o.Name() == "Map"
	}
	return false
}

func (r *reachedSet) declare(p *packages.Package) {
	for _, f := range p.Syntax {
		for _, group := range f.Comments {
			for _, c := range group.List {
				if fields, ok := rules.Linkname(c.Text); ok && len(fields) == 2 {
					here := p.PkgPath + "." + fields[0]
					r.linked[here] = append(r.linked[here], fields[1])
					r.linked[fields[1]] = append(r.linked[fields[1]], here)
				}
			}
		}
		for _, d := range f.Decls {
			switch d := d.(type) {
			case *ast.FuncDecl:
				r.declarations[p.TypesInfo.Defs[d.Name]] = declared{p, d}
			case *ast.GenDecl:
				var written *ast.ValueSpec
				for _, s := range d.Specs {
					switch s := s.(type) {
					case *ast.TypeSpec:
						r.declarations[p.TypesInfo.Defs[s.Name]] = declared{p, s}
					case *ast.ValueSpec:
						if d.Tok == token.CONST && s.Type == nil && len(s.Values) == 0 {
							r.repeats[s] = written
						} else {
							written = s
						}
						for _, n := range s.Names {
							r.declarations[p.TypesInfo.Defs[n]] = declared{p, s}
						}
					case *ast.ImportSpec:
					default:
						panic(fmt.Sprintf("a declaration of type %T", s))
					}
				}
			default:
				panic(fmt.Sprintf("a declaration of type %T", d))
			}
		}
	}
}

func (r *reachedSet) whole(p *packages.Package, d ast.Decl) {
	switch d := d.(type) {
	case *ast.FuncDecl:
		if o := p.TypesInfo.Defs[d.Name]; o != nil {
			r.object(o)
		}
		r.keep(p, d)
	case *ast.GenDecl:
		for _, s := range d.Specs {
			switch s := s.(type) {
			case *ast.TypeSpec:
				r.object(p.TypesInfo.Defs[s.Name])
			case *ast.ValueSpec:
				for _, n := range s.Names {
					r.object(p.TypesInfo.Defs[n])
				}
			case *ast.ImportSpec:
			default:
				panic(fmt.Sprintf("a declaration of type %T", s))
			}
		}
	default:
		panic(fmt.Sprintf("a declaration of type %T", d))
	}
}

func (r *reachedSet) object(o types.Object) {
	switch declared := o.(type) {
	case *types.Func:
		o = declared.Origin()
	case *types.Var:
		o = declared.Origin()
	case *types.TypeName, *types.Const:
	case *types.PkgName, *types.Builtin, *types.Nil, *types.Label, nil:
		return
	default:
		panic(fmt.Sprintf("an object of type %T", o))
	}
	if o.Pkg() == nil || o.Pkg() == types.Unsafe || r.objects[o] {
		return
	}
	in, isDeclared := r.declarations[o]
	if !isDeclared {
		return
	}
	r.objects[o] = true
	r.usesMaps = r.usesMaps || runtimeUsesMaps(o)
	if initServes(o) {
		r.started(in.pkg)
	}
	if name, ok := o.(*types.TypeName); ok {
		r.typeName(name)
	}
	if fd, ok := in.node.(*ast.FuncDecl); (!ok || fd.Body == nil) && !rules.NativePackage(in.pkg.PkgPath) {
		r.link(o)
	}
	r.keep(in.pkg, in.node)
}

func (r *reachedSet) link(o types.Object) {
	here := o.Pkg().Path() + "." + o.Name()
	for _, symbol := range r.linked[here] {
		p := r.packages[linkedPackage(symbol)]
		if p == nil {
			continue
		}
		name := strings.TrimPrefix(symbol, p.PkgPath+".")
		found := p.Types.Scope().Lookup(name)
		if receiver, method, ok := strings.Cut(name, "."); ok {
			t := p.Types.Scope().Lookup(strings.Trim(receiver, "(*)"))
			if t == nil {
				continue
			}
			found, _, _ = types.LookupFieldOrMethod(types.NewPointer(t.Type()), true, p.Types, method)
		}
		if found != nil && r.mayAskForLines(o.Pkg().Path(), found) {
			r.lineUsers[here] = true
		}
		if !rules.NativePackage(p.PkgPath) {
			r.object(found)
		}
	}
}

func (r *reachedSet) typeName(name *types.TypeName) {
	if in, ok := name.Type().Underlying().(*types.Interface); ok {
		r.interfaceMethods(in)
		return
	}
	named, ok := name.Type().(*types.Named)
	if !ok || name.IsAlias() {
		return
	}
	for m := range named.Methods() {
		if m.Exported() {
			r.exported = append(r.exported, m)
		}
		if rules.NativePackage(name.Pkg().Path()) || r.everyExported && m.Exported() || slices.ContainsFunc(r.calledByName[m.Name()], func(s *types.Signature) bool { return mayBe(s, m.Signature()) }) {
			r.object(m)
			continue
		}
		r.waiting[m.Name()] = append(r.waiting[m.Name()], m)
	}
}

func (r *reachedSet) interfaceMethods(in *types.Interface) {
	for m := range in.Methods() {
		r.called(m.Name(), m.Signature())
	}
}

func (r *reachedSet) called(name string, signature *types.Signature) {
	if slices.ContainsFunc(r.calledByName[name], func(s *types.Signature) bool { return types.Identical(s, signature) }) {
		return
	}
	r.calledByName[name] = append(r.calledByName[name], signature)
	var still []*types.Func
	for _, m := range r.waiting[name] {
		if mayBe(signature, m.Signature()) {
			r.object(m)
		} else {
			still = append(still, m)
		}
	}
	r.waiting[name] = still
}

func mayBe(called, method *types.Signature) bool {
	return types.Identical(called, method) || facts.HasTypeParam(called) || facts.HasTypeParam(method)
}

func (r *reachedSet) lookedUp() {
	if r.everyExported {
		return
	}
	r.everyExported = true
	for _, m := range r.exported {
		r.object(m)
	}
}

func (r *reachedSet) keep(p *packages.Package, node ast.Node) {
	if r.declsKept[node] {
		return
	}
	r.declsKept[node] = true
	r.next = append(r.next, func() { r.walk(p, node) })
}

func (r *reachedSet) walk(p *packages.Package, node ast.Node) {
	var ofNamed ast.Expr
	switch node := node.(type) {
	case *ast.TypeSpec:
		if !node.Assign.IsValid() {
			ofNamed = node.Type
		}
	case *ast.ValueSpec:
		for _, n := range node.Names {
			if o := p.TypesInfo.Defs[n]; o != nil {
				r.objects[o] = true
				r.typesIn(o.Type())
			}
		}
	case *ast.FuncDecl:
	default:
		panic(fmt.Sprintf("a declaration of type %T", node))
	}
	if fd, ok := node.(*ast.FuncDecl); ok && rules.NativePackage(p.PkgPath) {
		node = &ast.FuncDecl{Recv: fd.Recv, Name: fd.Name, Type: fd.Type}
	}
	r.linesUsed(p, node)
	if s, ok := node.(*ast.ValueSpec); ok && r.repeats[s] != nil {
		node = r.repeats[s]
	}
	ast.Inspect(node, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok {
			if o := p.TypesInfo.Uses[id]; o != nil {
				r.object(o)
				if f, ok := o.(*types.Func); ok && f.Pkg() != nil {
					r.opensFiles = r.opensFiles || opensFiles(f, p.Module == nil)
				}
				if f, ok := o.(*types.Func); ok && !describesTypes(p.PkgPath) && looksUpMethods(f) {
					r.lookedUp()
				}
			}
		}
		if x, ok := n.(ast.Expr); ok {
			if t := p.TypesInfo.TypeOf(x); t != nil {
				if _, ok := t.Underlying().(*types.Map); ok {
					r.usesMaps = true
				}
			}
			switch t := types.Unalias(p.TypesInfo.TypeOf(x)).(type) {
			case *types.Interface:
				r.interfaceMethods(t)
			case *types.Struct:
				if x != ofNamed {
					r.promoted(t)
				}
			}
		}
		return true
	})
}

func (r *reachedSet) typesIn(t types.Type) {
	switch t := types.Unalias(t).(type) {
	case *types.Named:
		r.object(t.Origin().Obj())
		for a := range t.TypeArgs().Types() {
			r.typesIn(a)
		}
	case *types.Pointer:
		r.typesIn(t.Elem())
	case *types.Slice:
		r.typesIn(t.Elem())
	case *types.Array:
		r.typesIn(t.Elem())
	case *types.Chan:
		r.typesIn(t.Elem())
	case *types.Map:
		r.typesIn(t.Key())
		r.typesIn(t.Elem())
	}
}

func (r *reachedSet) promoted(t *types.Struct) {
	for f := range t.Fields() {
		if f.Embedded() {
			set := types.NewMethodSet(t)
			if _, pointer := types.Unalias(f.Type()).(*types.Pointer); !pointer {
				set = types.NewMethodSet(types.NewPointer(t))
			}
			for m := range set.Methods() {
				r.object(m.Obj())
			}
		}
	}
}

func describesTypes(path string) bool {
	switch path {
	case "reflect", "internal/reflectlite", "internal/abi", "runtime":
		return true
	}
	return false
}

var (
	aMethod = regexp.MustCompile(`\breflect\.Method\b`)
	aValue  = regexp.MustCompile(`\breflect\.Value\b`)
)

func looksUpMethods(f *types.Func) bool {
	results := f.Signature().Results().String()
	switch f.Name() {
	case "NumMethod":
		return true
	case "Method", "MethodByName":
		return aMethod.MatchString(results) || aValue.MatchString(results)
	}
	return aMethod.MatchString(results)
}

var rustName = regexp.MustCompile(`[A-Za-z_][A-Za-z0-9_]*`)

func (r *reachedSet) namedIn(rust string, p *packages.Package) {
	names := map[string]bool{}
	for _, name := range rustName.FindAllString(rust, -1) {
		names[name] = true
	}
	for o := range r.declarations {
		if o == nil || !names[o.Name()] {
			continue
		}
		if o.Pkg() == p.Types || o.Parent() == o.Pkg().Scope() && slices.Contains(p.Types.Imports(), o.Pkg()) {
			r.object(o)
		}
	}
}

func (r *reachedSet) keptNames(roots []*packages.Package) map[string][]string {
	names := map[string][]string{}
	for o := range r.objects {
		names[o.Pkg().Path()] = append(names[o.Pkg().Path()], types.ObjectString(o, nil))
	}
	packages.Visit(roots, nil, func(p *packages.Package) { sort.Strings(names[p.PkgPath]) })
	return names
}
