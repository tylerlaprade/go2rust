package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"os"
	"sort"
	"strings"

	"golang.org/x/tools/go/ast/astutil"
)

// An interface type written as a literal with methods, as in
// chan interface{ m() }, var w interface{ Write([]byte) (int, error) } or
// x.(interface{ Unwrap() error }), has no name to make a Rust trait of. The
// translation writes every such literal of the main package as the name of a
// package-level interface type declared for its method set, and so
// translates it as it translates any declared interface: a trait, the impls
// of the types that implement it, conversions and assertions.
//
// Literals with one method set are one type in Go, so they share one
// declaration. A named interface type is still a different type from the
// literal, as it is in Go; it converts to and from the literal's type by
// method set, as it does in Go.
//
// Left as written are literals that name a type parameter or a type
// declared inside a function, which a package-level declaration could not
// name, constraints, which hold type sets rather than method sets, and
// literals with the method set of error, which translates as Rust's error
// trait.

// anonymousInterfaceTypeName starts the names of the declared types.
const anonymousInterfaceTypeName = "AnonymousInterface"

// nameAnonymousInterfaces writes the files' interface literals as declared
// types. It returns a function that puts the literals back and takes the
// declarations away, and whether it rewrote any; the caller type-checks the
// files again.
func nameAnonymousInterfaces(info *types.Info, files []*ast.File) (func(), bool) {
	pkg := packageOfDefs(info)
	if pkg == nil || info.Types == nil {
		return func() {}, false
	}
	skip := anonymousInterfaceLiteralsKept(files)
	type declared struct {
		name string
		file *ast.File
		decl *ast.GenDecl
	}
	byKey := map[string]*declared{}
	var decls []*declared
	type replaced struct {
		ident   *ast.Ident
		literal *ast.InterfaceType
	}
	var done []replaced
	taken := func(name string) bool {
		if pkg.Scope().Lookup(name) != nil {
			return true
		}
		for _, d := range decls {
			if d.name == name {
				return true
			}
		}
		return false
	}
	for _, file := range files {
		astutil.Apply(file, func(c *astutil.Cursor) bool {
			literal, ok := c.Node().(*ast.InterfaceType)
			if !ok || skip[literal] {
				return true
			}
			iface, ok := info.Types[literal].Type.(*types.Interface)
			if !ok || !anonymousInterfaceCanBeDeclared(pkg, iface) {
				return true
			}
			key := anonymousInterfaceMethodSetKey(iface)
			d := byKey[key]
			ident := &ast.Ident{NamePos: literal.Pos()}
			if d == nil {
				name := fmt.Sprintf("%s%d", anonymousInterfaceTypeName, len(decls)+1)
				for taken(name) {
					name += "_"
				}
				// The first literal of the method set moves into the
				// declaration, which goes in its file, whose imports name
				// the packages its methods use.
				decl := &ast.GenDecl{
					Tok:    token.TYPE,
					TokPos: file.End(),
					Specs: []ast.Spec{&ast.TypeSpec{
						Name: &ast.Ident{Name: name, NamePos: file.End()},
						Type: literal,
					}},
				}
				d = &declared{name: name, file: file, decl: decl}
				byKey[key] = d
				decls = append(decls, d)
			}
			ident.Name = d.name
			c.Replace(ident)
			done = append(done, replaced{ident: ident, literal: literal})
			// The literal's own method signatures hold no literal that
			// can be declared on its own before the literal is.
			return false
		}, nil)
	}
	if len(done) == 0 {
		return func() {}, false
	}
	for _, d := range decls {
		d.file.Decls = append(d.file.Decls, d.decl)
	}
	undo := func() {
		literals := make(map[*ast.Ident]*ast.InterfaceType, len(done))
		for _, r := range done {
			literals[r.ident] = r.literal
		}
		for _, file := range files {
			astutil.Apply(file, func(c *astutil.Cursor) bool {
				if ident, ok := c.Node().(*ast.Ident); ok && literals[ident] != nil {
					c.Replace(literals[ident])
				}
				return true
			}, nil)
		}
		for _, d := range decls {
			kept := d.file.Decls[:0]
			for _, decl := range d.file.Decls {
				if decl != d.decl {
					kept = append(kept, decl)
				}
			}
			d.file.Decls = kept
		}
	}
	return undo, true
}

// anonymousInterfaceLiteralsKept finds the interface literals that are
// written as they are: the type of a type declaration, which names it
// already, and a literal inside a type parameter list, which is a
// constraint.
func anonymousInterfaceLiteralsKept(files []*ast.File) map[*ast.InterfaceType]bool {
	kept := map[*ast.InterfaceType]bool{}
	keepAllIn := func(node ast.Node) {
		ast.Inspect(node, func(n ast.Node) bool {
			if literal, ok := n.(*ast.InterfaceType); ok {
				kept[literal] = true
			}
			return true
		})
	}
	for _, file := range files {
		ast.Inspect(file, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.TypeSpec:
				if literal, ok := n.Type.(*ast.InterfaceType); ok && !n.Assign.IsValid() {
					kept[literal] = true
				}
				if n.TypeParams != nil {
					keepAllIn(n.TypeParams)
				}
			case *ast.FuncType:
				if n.TypeParams != nil {
					keepAllIn(n.TypeParams)
				}
			}
			return true
		})
	}
	return kept
}

// anonymousInterfaceCanBeDeclared reports whether a package-level type
// declaration of pkg can be iface: it has methods and only methods, they
// name no type parameter and no type declared inside a function, and its
// method set is not error's.
func anonymousInterfaceCanBeDeclared(pkg *types.Package, iface *types.Interface) bool {
	if iface == nil || iface.NumMethods() == 0 || !iface.IsMethodSet() {
		return false
	}
	if errorIface, ok := types.Universe.Lookup("error").Type().Underlying().(*types.Interface); ok && types.Identical(iface, errorIface) {
		return false
	}
	seen := map[types.Type]bool{}
	var declarable func(t types.Type) bool
	declarable = func(t types.Type) bool {
		if t == nil || seen[t] {
			return true
		}
		seen[t] = true
		switch t := t.(type) {
		case *types.TypeParam:
			return false
		case *types.Alias:
			obj := t.Obj()
			if obj.Pkg() == pkg && obj.Parent() != pkg.Scope() {
				return false
			}
			return declarable(types.Unalias(t))
		case *types.Named:
			obj := t.Obj()
			if obj.Pkg() == pkg && obj.Parent() != pkg.Scope() {
				return false
			}
			if args := t.TypeArgs(); args != nil {
				for i := 0; i < args.Len(); i++ {
					if !declarable(args.At(i)) {
						return false
					}
				}
			}
			return true
		case *types.Pointer:
			return declarable(t.Elem())
		case *types.Slice:
			return declarable(t.Elem())
		case *types.Array:
			return declarable(t.Elem())
		case *types.Map:
			return declarable(t.Key()) && declarable(t.Elem())
		case *types.Chan:
			return declarable(t.Elem())
		case *types.Tuple:
			for i := 0; i < t.Len(); i++ {
				if !declarable(t.At(i).Type()) {
					return false
				}
			}
			return true
		case *types.Signature:
			return declarable(t.Params()) && declarable(t.Results())
		case *types.Struct:
			for i := 0; i < t.NumFields(); i++ {
				if !declarable(t.Field(i).Type()) {
					return false
				}
			}
			return true
		case *types.Interface:
			for i := 0; i < t.NumMethods(); i++ {
				if !declarable(t.Method(i).Type()) {
					return false
				}
			}
			for i := 0; i < t.NumEmbeddeds(); i++ {
				if !declarable(t.EmbeddedType(i)) {
					return false
				}
			}
			return true
		}
		return true
	}
	return declarable(iface)
}

// anonymousInterfaceMethodSetKey is the same for two interface literals
// exactly when they are one type: the same method names, with identical
// signatures, parameter names aside.
func anonymousInterfaceMethodSetKey(iface *types.Interface) string {
	var key strings.Builder
	typeString := func(t types.Type) string {
		return types.TypeString(t, func(p *types.Package) string { return p.Path() })
	}
	tuple := func(t *types.Tuple, variadic bool) {
		key.WriteString("(")
		for i := 0; i < t.Len(); i++ {
			if i > 0 {
				key.WriteString(",")
			}
			if variadic && i == t.Len()-1 {
				key.WriteString("...")
			}
			key.WriteString(typeString(t.At(i).Type()))
		}
		key.WriteString(")")
	}
	methods := make([]*types.Func, iface.NumMethods())
	for i := range methods {
		methods[i] = iface.Method(i)
	}
	sort.Slice(methods, func(i, j int) bool { return methods[i].Id() < methods[j].Id() })
	for _, method := range methods {
		sig := method.Type().(*types.Signature)
		key.WriteString(method.Id())
		tuple(sig.Params(), sig.Variadic())
		tuple(sig.Results(), false)
		key.WriteString(";")
	}
	return key.String()
}

func reportAnonymousInterfaceRewriteError(err error) {
	if err != nil {
		fmt.Fprintf(os.Stderr, "Warning: interface literals kept as written; naming them did not type-check: %v\n", err)
	}
}

// nameMainAnonymousInterfaces writes the main package's interface literals
// as declared types and type-checks the package again.
func (pl *PackageLoader) nameMainAnonymousInterfaces() {
	pkg := pl.mainPkg
	if pkg == nil || pkg.Types == nil || pkg.TypesInfo == nil || len(pkg.Syntax) == 0 {
		return
	}
	undo, ok := nameAnonymousInterfaces(pkg.TypesInfo, pkg.Syntax)
	if !ok {
		return
	}
	fileSet := pkg.Fset
	if fileSet == nil {
		fileSet = pl.fileSet
	}
	ti, err := NewTypeInfoWithImporter(pkg.PkgPath, pkg.Syntax, fileSet, pl.projectImporter())
	if err != nil || ti == nil {
		reportAnonymousInterfaceRewriteError(err)
		undo()
		return
	}
	pkg.Types = ti.pkg
	pkg.TypesInfo = ti.info
}
