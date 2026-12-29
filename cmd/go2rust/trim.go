package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"maps"
	"slices"
	"sort"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

type importedTypes func(path string) (*types.Package, error)

func (f importedTypes) Import(path string) (*types.Package, error) { return f(path) }

func trim(roots []*packages.Package, kept map[sourcePlace]bool) (empty map[string]bool, err error) {
	r := declarationsOf(roots)
	for _, d := range r.declarations {
		r.declsKept[d.node] = kept[placeOf(d.pkg, d.node)]
	}
	empty = map[string]bool{}
	var all []*packages.Package
	packages.Visit(roots, nil, func(p *packages.Package) { all = append(all, p) })
	before := map[*types.Package]*packages.Package{}
	for _, p := range all {
		before[p.Types] = p
		if hasRust(p) {
			empty[p.PkgPath] = !r.cut(p)
		}
	}
	for _, p := range all {
		if !hasRust(p) {
			continue
		}
		if err := r.checkAgain(p, before, empty); err != nil {
			return nil, err
		}
	}
	return empty, nil
}

func (r *reachedSet) cut(p *packages.Package) bool {
	kept := false
	for _, f := range p.Syntax {
		var decls []ast.Decl
		var written []writtenAt
		for _, d := range f.Decls {
			g, ok := d.(*ast.GenDecl)
			if !ok {
				written = append(written, writtenWhere(d.(*ast.FuncDecl).Doc, d, nil, r.declsKept[d]))
				if r.declsKept[d] {
					decls = append(decls, d)
				}
				continue
			}
			if g.Tok == token.IMPORT {
				decls = append(decls, d)
				continue
			}
			whole, specs := writtenWhere(g.Doc, g, nil, false), g.Specs
			g.Specs = nil
			for _, s := range specs {
				doc, beside := specComments(s)
				written = append(written, writtenWhere(doc, s, beside, r.declsKept[s]))
			}
			if g.Tok == token.CONST {
				specs = r.constantsKept(specs)
			}
			for _, s := range specs {
				if r.declsKept[s] || g.Tok == token.CONST && isBlank(s) {
					g.Specs = append(g.Specs, s)
				}
			}
			if len(g.Specs) > 0 {
				decls = append(decls, g)
				if g.Doc != nil {
					written = append(written, writtenAt{g.Doc.Pos(), g.Doc.End(), true})
				}
			} else {
				written = append(written, whole)
			}
		}
		kept = kept || slices.ContainsFunc(decls, func(d ast.Decl) bool {
			g, ok := d.(*ast.GenDecl)
			return !ok || g.Tok != token.IMPORT
		})
		f.Decls = decls
		f.Comments = slices.DeleteFunc(f.Comments, func(c *ast.CommentGroup) bool {
			return c.Pos() > f.Package && besideOnlyDropped(written, c)
		})
		dropUnusedImports(f, p.TypesInfo)
	}
	return kept
}

func (r *reachedSet) constantsKept(specs []ast.Spec) []ast.Spec {
	last := -1
	repeated := map[ast.Spec]bool{}
	for i, s := range specs {
		if r.declsKept[s] {
			last = i
			if from := r.repeats[s.(*ast.ValueSpec)]; from != nil {
				repeated[from] = true
			}
		}
	}
	kept := slices.Clone(specs[:last+1])
	for i, s := range kept {
		s := s.(*ast.ValueSpec)
		if r.declsKept[s] {
			continue
		}
		blank := &ast.ValueSpec{Type: s.Type, Values: s.Values}
		if len(s.Values) > 0 && !repeated[s] {
			blank.Type, blank.Values = nil, nil
		}
		for _, n := range s.Names {
			blank.Names = append(blank.Names, &ast.Ident{NamePos: n.Pos(), Name: "_"})
			if len(s.Values) > 0 && !repeated[s] {
				blank.Values = append(blank.Values, &ast.BasicLit{ValuePos: n.Pos(), Kind: token.INT, Value: "0"})
			}
		}
		kept[i] = blank
	}
	return kept
}

func isBlank(s ast.Spec) bool {
	v, ok := s.(*ast.ValueSpec)
	return ok && !slices.ContainsFunc(v.Names, func(n *ast.Ident) bool { return n.Name != "_" })
}

func specComments(s ast.Spec) (doc, beside *ast.CommentGroup) {
	switch s := s.(type) {
	case *ast.ValueSpec:
		return s.Doc, s.Comment
	case *ast.TypeSpec:
		return s.Doc, s.Comment
	default:
		panic(fmt.Sprintf("a declaration of type %T", s))
	}
}

type writtenAt struct {
	from, to token.Pos
	kept     bool
}

func besideOnlyDropped(written []writtenAt, c *ast.CommentGroup) bool {
	var before, after *writtenAt
	for i := range written {
		w := &written[i]
		switch {
		case w.from <= c.Pos() && c.End() <= w.to:
			return !w.kept
		case w.to <= c.Pos() && (before == nil || w.to > before.to):
			before = w
		case w.from >= c.End() && (after == nil || w.from < after.from):
			after = w
		}
	}
	return (before != nil || after != nil) && (before == nil || !before.kept) && (after == nil || !after.kept)
}

func writtenWhere(doc *ast.CommentGroup, n ast.Node, beside *ast.CommentGroup, kept bool) writtenAt {
	from, to := n.Pos(), n.End()
	if doc != nil {
		from = doc.Pos()
	}
	if beside != nil {
		to = beside.End()
	}
	return writtenAt{from, to, kept}
}

func dropUnusedImports(f *ast.File, info *types.Info) {
	used, usedBare, qualified := map[types.Object]bool{}, map[*types.Package]bool{}, map[*ast.Ident]bool{}
	for _, d := range f.Decls {
		ast.Inspect(d, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.SelectorExpr:
				qualified[n.Sel] = true
			case *ast.Ident:
				if name, ok := info.Uses[n].(*types.PkgName); ok {
					used[name] = true
				} else if o := info.Uses[n]; !qualified[n] && o != nil && o.Pkg() != nil && o.Parent() == o.Pkg().Scope() {
					usedBare[o.Pkg()] = true
				}
			}
			return true
		})
	}
	unused := func(s ast.Spec) bool {
		imp, ok := s.(*ast.ImportSpec)
		if !ok || imp.Name != nil && imp.Name.Name == "_" {
			return false
		}
		if imp.Name != nil && imp.Name.Name == "." {
			return !usedBare[info.PkgNameOf(imp).Imported()]
		}
		return !used[info.PkgNameOf(imp)]
	}
	f.Decls = slices.DeleteFunc(f.Decls, func(d ast.Decl) bool {
		g, ok := d.(*ast.GenDecl)
		if !ok || g.Tok != token.IMPORT {
			return false
		}
		g.Specs = slices.DeleteFunc(g.Specs, unused)
		return len(g.Specs) == 0
	})
	f.Imports = slices.DeleteFunc(f.Imports, func(s *ast.ImportSpec) bool { return unused(s) })
}

func (r *reachedSet) checkAgain(p *packages.Package, before map[*types.Package]*packages.Package, empty map[string]bool) error {
	config := &types.Config{
		IgnoreFuncBodies: rules.NativePackage(p.PkgPath),
		Sizes:            p.TypesSizes,
		GoVersion:        p.Types.GoVersion(),
		Importer: importedTypes(func(path string) (*types.Package, error) {
			if path == "unsafe" {
				return types.Unsafe, nil
			}
			if imported := p.Imports[path]; imported != nil {
				return imported.Types, nil
			}
			if imported := r.packages[path]; imported != nil {
				return imported.Types, nil
			}
			return nil, fmt.Errorf("%s is not loaded", path)
		}),
	}
	info := &types.Info{
		Types:        map[ast.Expr]types.TypeAndValue{},
		Defs:         map[*ast.Ident]types.Object{},
		Uses:         map[*ast.Ident]types.Object{},
		Implicits:    map[ast.Node]types.Object{},
		Instances:    map[*ast.Ident]types.Instance{},
		Scopes:       map[ast.Node]*types.Scope{},
		Selections:   map[*ast.SelectorExpr]*types.Selection{},
		FileVersions: map[*ast.File]string{},
	}
	trimmed := types.NewPackage(p.Types.Path(), p.Types.Name())
	if err := types.NewChecker(config, p.Fset, trimmed, info).Files(p.Syntax); err != nil {
		return fmt.Errorf("%s without what the program never uses: %w", p.PkgPath, err)
	}
	started := map[ast.Expr]int{}
	for i, initializer := range p.TypesInfo.InitOrder {
		started[initializer.Rhs] = i
	}
	sort.SliceStable(info.InitOrder, func(i, j int) bool {
		return started[info.InitOrder[i].Rhs] < started[info.InitOrder[j].Rhs]
	})
	var imports []*types.Package
	for _, imported := range p.Types.Imports() {
		switch q := before[imported]; {
		case imported == types.Unsafe:
			imports = append(imports, imported)
		case q == nil:
			return fmt.Errorf("%s imports %s, which is not loaded", p.PkgPath, imported.Path())
		case !empty[q.PkgPath]:
			imports = append(imports, q.Types)
		}
	}
	trimmed.SetImports(imports)
	p.Types, p.TypesInfo = trimmed, info
	return nil
}

func (t *translator) imports(p *packages.Package) []*packages.Package {
	paths := make([]string, 0, len(p.Imports))
	for path := range p.Imports {
		paths = append(paths, path)
	}
	sort.Strings(paths)
	var imported []*packages.Package
	add := func(q *packages.Package) {
		if !slices.Contains(imported, q) {
			imported = append(imported, q)
		}
	}
	for _, path := range paths {
		q := p.Imports[path]
		switch {
		case !hasRust(q):
		case !t.empty[q.PkgPath]:
			add(q)
		case translatesImports(q):
			for _, below := range t.imports(q) {
				add(below)
			}
		}
	}
	return imported
}

func hasRust(p *packages.Package) bool { return p.PkgPath != "unsafe" && !isPrinter(p) }

func planTrimmed(translators []*translator, targets []string) error {
	for {
		err := forEach(targets, func(i int, target string) error { return translators[i].planTrimmed() })
		needFmt := neededElsewhere(translators)
		if err != nil || len(needFmt) == 0 {
			return err
		}
		for _, t := range translators {
			maps.Copy(needFmt, t.printing.needed)
		}
		for _, t := range translators {
			t.printing = printing{needed: needFmt}
		}
	}
}

func (t *translator) planTrimmed() error {
	var byTests *reachedSet
	if !t.tree.tests.none() {
		t.pushed, t.infos = map[string]string{}, map[*types.Package]*types.Info{}
		mains, err := t.loadTests()
		if err != nil {
			return err
		}
		wholly := func(p *packages.Package) bool { return onlyForTests(p) || t.tree.module.holds(p) }
		byTests = reachedFrom(mains, nil, wholly, t.adapters, t.hooks, rules.CalledByTestPrograms(), nil)
	}
	pkgs := t.roots
	if pkgs == nil {
		var err error
		if pkgs, err = t.loadProgram(); err != nil {
			return err
		}
	}
	t.printing.decide(slices.Concat(pkgs, t.shared))
	reached := reachedFrom(pkgs, t.shared, t.tree.module.holds, t.adapters, t.hooks, nil, byTests)
	t.kept, t.keptAt = reached.keptNames(slices.Concat(pkgs, t.shared)), reached.places()
	if byTests != nil {
		maps.Copy(t.keptAt, byTests.places())
	}
	t.planned = t.crateKeys(slices.Concat(pkgs, t.shared), t.pushed, t.parsedSource)
	written := reached.packagesKept(t.keptAt)
	maps.DeleteFunc(t.planned, func(path, _ string) bool { return !written[path] })
	t.roots, t.shared, t.infos, t.printing.fmtOf = nil, nil, nil, nil
	t.parsed.Clear()
	return nil
}
