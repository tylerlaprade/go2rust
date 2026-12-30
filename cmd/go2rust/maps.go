package main

import (
	"go/ast"
	"go/types"
	"slices"

	"golang.org/x/tools/go/packages"
)

func (t *translator) startsMaps(p *packages.Package) bool {
	if len(t.runtimeSources) == 0 {
		return false
	}
	if t.tree == nil {
		return isCommand(p)
	}
	if !isCommand(p) {
		return !t.inTheProgram(p) && !below(t.runtimeSources...)[p.PkgPath] && namesMaps(p)
	}
	starts := false
	packages.Visit([]*packages.Package{p}, translatesImports, func(q *packages.Package) {
		starts = starts || t.inTheProgram(q) && namesMaps(q)
	})
	return starts
}

func (t *translator) inTheProgram(p *packages.Package) bool {
	return onlyForTests(p) || t.tree.module.holds(p)
}

func namesMaps(p *packages.Package) bool {
	return slices.ContainsFunc(p.Syntax, func(f *ast.File) bool {
		found := false
		ast.Inspect(f, func(n ast.Node) bool {
			if id, ok := n.(*ast.Ident); ok {
				o := p.TypesInfo.ObjectOf(id)
				found = found || o != nil && o.Pkg() != nil && runtimeUsesMaps(o)
			}
			if x, ok := n.(ast.Expr); ok {
				found = found || isMap(p.TypesInfo.TypeOf(x))
			}
			return !found
		})
		return found
	})
}

func isMap(t types.Type) bool {
	if t == nil {
		return false
	}
	_, ok := t.Underlying().(*types.Map)
	return ok
}
