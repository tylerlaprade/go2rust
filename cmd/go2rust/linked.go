package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"maps"
	"slices"
	"strconv"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

func importLinked(pkgs []*packages.Package) error {
	loaded := map[string]*packages.Package{}
	packages.Visit(pkgs, nil, func(p *packages.Package) { loaded[p.ID] = p })
	for _, name := range slices.Sorted(maps.Keys(loaded)) {
		p := loaded[name]
		if rules.NativePackage(p.PkgPath) {
			continue
		}
		names, err := linkedNames(p)
		if err != nil {
			return err
		}
		for _, linked := range names {
			path := linkedPath(linked.name)
			if path == "" || path == p.PkgPath {
				continue
			}
			from := loaded[packageIDFor(path, p.ForTest)]
			if from == nil {
				from = loaded[path]
			}
			if linked.kind == givenVariable && from != nil {
				return fmt.Errorf("%s gives the variable %s its value through a linkname, which go2rust cannot translate", p.PkgPath, linked.name)
			}
			if rules.NativePackage(path) {
				continue
			}
			if p.ForTest == "" {
				for _, other := range loaded {
					if other.PkgPath == path && other.ForTest != "" {
						return fmt.Errorf("%s uses %s through a linkname, and the tests of %s build that package again without %s", p.PkgPath, linked.name, other.ForTest, p.PkgPath)
					}
				}
			}
			if linked.kind == givenVariable {
				continue
			}
			if linked.kind == usedVariable && from != nil && len(from.Syntax) > 0 && !declaresVariable(from, linked.name) {
				return fmt.Errorf("%s uses the variable %s through a linkname, but %s does not declare it", p.PkgPath, linked.name, path)
			}
			if p.Imports[path] != nil {
				continue
			}
			if from == nil {
				if linked.kind == usedVariable {
					return fmt.Errorf("%s uses the variable %s through a linkname, which go2rust cannot translate in a program that does not import %s", p.PkgPath, linked.name, path)
				}
				return fmt.Errorf("%s uses %s through a linkname, so a program that imports %s must import %s too, as Go's linker requires", p.PkgPath, linked.name, p.PkgPath, path)
			}
			if from.Imports[p.PkgPath] == p && importedBlank(from, p.PkgPath) {
				initializeAfter(p, from, loaded)
			}
			if dependsOn(from, p) {
				return fmt.Errorf("%s uses %s through a linkname and %s imports %s, but Rust crates cannot depend on each other in a circle", p.PkgPath, linked.name, path, p.PkgPath)
			}
			p.Imports[path] = from
			p.Types.SetImports(append(p.Types.Imports(), from.Types))
		}
	}
	return nil
}

func importedBlank(p *packages.Package, path string) bool {
	for _, f := range p.Syntax {
		for _, imp := range f.Imports {
			if imp.Path.Value == strconv.Quote(path) && (imp.Name == nil || imp.Name.Name != "_") {
				return false
			}
		}
	}
	return true
}

func initializeAfter(p, from *packages.Package, loaded map[string]*packages.Package) {
	delete(from.Imports, p.PkgPath)
	from.Types.SetImports(slices.DeleteFunc(slices.Clone(from.Types.Imports()), func(imp *types.Package) bool { return imp == p.Types }))
	for _, importer := range loaded {
		if importer != p && importer.Imports[from.PkgPath] == from {
			importer.Imports[p.PkgPath] = p
		}
	}
}

func linkedPath(name string) string {
	slash := strings.LastIndex(name, "/")
	path, _, inAPackage := strings.Cut(name[slash+1:], ".")
	if !inAPackage {
		return ""
	}
	return name[:slash+1] + path
}

type linkedKind int

const (
	usedFunction linkedKind = iota
	usedVariable
	givenVariable
)

type linkedName struct {
	name string
	kind linkedKind
}

func linkableDeclarations(p *packages.Package) map[string]linkedKind {
	kinds := map[string]linkedKind{}
	for _, f := range p.Syntax {
		for _, d := range f.Decls {
			switch d := d.(type) {
			case *ast.FuncDecl:
				if d.Recv == nil && d.Body == nil {
					kinds[d.Name.Name] = usedFunction
				}
			case *ast.GenDecl:
				for _, s := range d.Specs {
					if v, ok := s.(*ast.ValueSpec); ok && d.Tok == token.VAR {
						for _, n := range v.Names {
							kinds[n.Name] = usedVariable
							if len(v.Values) > 0 {
								kinds[n.Name] = givenVariable
							}
						}
					}
				}
			default:
				panic(fmt.Sprintf("a declaration of type %T", d))
			}
		}
	}
	return kinds
}

func linkedNames(p *packages.Package) ([]linkedName, error) {
	inAssembly, err := assemblyOf(p)
	if err != nil {
		return nil, err
	}
	kinds := linkableDeclarations(p)
	var names []linkedName
	for _, name := range slices.Sorted(maps.Keys(kinds)) {
		if behind := inAssembly.goFunctionBehind(name, p.PkgPath); kinds[name] == usedFunction && behind != "" {
			names = append(names, linkedName{behind, usedFunction})
		}
	}
	for _, f := range p.Syntax {
		for _, group := range f.Comments {
			for _, c := range group.List {
				if fields, ok := rules.Linkname(c.Text); ok && len(fields) == 2 {
					if kind, ok := kinds[fields[0]]; ok {
						names = append(names, linkedName{fields[1], kind})
					}
				}
			}
		}
	}
	return names, nil
}

func declaresVariable(p *packages.Package, name string) bool {
	kind, ok := linkableDeclarations(p)[strings.TrimPrefix(name, p.PkgPath+".")]
	return ok && kind != usedFunction
}

func dependsOn(p, other *packages.Package) bool {
	found := false
	packages.Visit([]*packages.Package{p}, func(q *packages.Package) bool {
		found = found || q == other
		return !found
	}, nil)
	return found
}
