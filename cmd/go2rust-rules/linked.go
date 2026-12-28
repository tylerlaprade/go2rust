package main

import (
	"fmt"
	"go/ast"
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
		for _, function := range linkedFunctions(p) {
			slash := strings.LastIndex(function, "/")
			path, _, _ := strings.Cut(function[slash+1:], ".")
			path = function[:slash+1] + path
			if path == p.PkgPath || rules.NativePackage(path) {
				continue
			}
			from := loaded[packageIDFor(path, p.ForTest)]
			if from == nil {
				from = loaded[path]
			}
			if p.ForTest == "" {
				for _, other := range loaded {
					if other.PkgPath == path && other.ForTest != "" {
						return fmt.Errorf("%s calls %s through a linkname, and the tests of %s build that package again without %s", p.PkgPath, function, other.ForTest, p.PkgPath)
					}
				}
			}
			if p.Imports[path] != nil {
				continue
			}
			if from == nil {
				return fmt.Errorf("%s calls %s through a linkname, so a program that imports %s must import %s too, as Go's linker requires", p.PkgPath, function, p.PkgPath, path)
			}
			if from.Imports[p.PkgPath] == p && importedBlank(from, p.PkgPath) {
				initializeAfter(p, from, loaded)
			}
			if dependsOn(from, p) {
				return fmt.Errorf("%s calls %s through a linkname and %s imports %s, but Rust crates cannot depend on each other in a circle", p.PkgPath, function, path, p.PkgPath)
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

func linkedFunctions(p *packages.Package) []string {
	var functions []string
	for _, f := range p.Syntax {
		bodyless := map[string]bool{}
		for _, d := range f.Decls {
			if fd, ok := d.(*ast.FuncDecl); ok && fd.Recv == nil && fd.Body == nil {
				bodyless[fd.Name.Name] = true
			}
		}
		for _, group := range f.Comments {
			for _, c := range group.List {
				if fields, ok := rules.Linkname(c.Text); ok && len(fields) == 2 && bodyless[fields[0]] {
					functions = append(functions, fields[1])
				}
			}
		}
	}
	return functions
}

func dependsOn(p, other *packages.Package) bool {
	found := false
	packages.Visit([]*packages.Package{p}, func(q *packages.Package) bool {
		found = found || q == other
		return !found
	}, nil)
	return found
}
