package main

import (
	"fmt"
	"go/ast"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

func importLinked(pkgs []*packages.Package) error {
	loaded := map[string]*packages.Package{}
	packages.Visit(pkgs, nil, func(p *packages.Package) { loaded[p.PkgPath] = p })
	for _, p := range loaded {
		if rules.NativePackage(p.PkgPath) {
			continue
		}
		functions, err := linkedFunctions(p)
		if err != nil {
			return err
		}
		for _, function := range functions {
			slash := strings.LastIndex(function, "/")
			path, _, _ := strings.Cut(function[slash+1:], ".")
			path = function[:slash+1] + path
			if path == p.PkgPath || p.Imports[path] != nil || rules.NativePackage(path) {
				continue
			}
			from := loaded[path]
			if from == nil {
				return fmt.Errorf("%s calls %s through a linkname, so a program that imports %s must import %s too, as Go's linker requires", p.PkgPath, function, p.PkgPath, path)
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

func linkedFunctions(p *packages.Package) ([]string, error) {
	inAssembly, err := assemblyOf(p)
	if err != nil {
		return nil, err
	}
	var functions []string
	for _, f := range p.Syntax {
		bodyless := map[string]bool{}
		for _, d := range f.Decls {
			if fd, ok := d.(*ast.FuncDecl); ok && fd.Recv == nil && fd.Body == nil {
				bodyless[fd.Name.Name] = true
				if behind := inAssembly.goFunctionBehind(fd.Name.Name, p.PkgPath); behind != "" {
					functions = append(functions, behind)
				}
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
	return functions, nil
}

func dependsOn(p, other *packages.Package) bool {
	found := false
	packages.Visit([]*packages.Package{p}, func(q *packages.Package) bool {
		found = found || q == other
		return !found
	}, nil)
	return found
}
