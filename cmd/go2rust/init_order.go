package main

import (
	"container/heap"
	"fmt"
	"go/ast"
	"go/token"
	"maps"
	"os/exec"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"
)

type initGraph struct {
	main    string
	imports map[string][]string
}

func newInitGraph(main *packages.Package, fmtOf map[*packages.Package]*packages.Package) (g initGraph, byPath map[string]*packages.Package) {
	g, byPath = initGraph{main: main.PkgPath, imports: map[string][]string{}}, map[string]*packages.Package{}
	var unlinked []*packages.Package
	add := func(p *packages.Package) {
		if !hasRust(p) {
			return
		}
		byPath[p.PkgPath] = p
		g.imports[p.PkgPath] = nil
		for _, imported := range p.Imports {
			if hasRust(imported) {
				g.imports[p.PkgPath] = append(g.imports[p.PkgPath], imported.PkgPath)
			}
		}
		if imported, ok := fmtOf[p]; ok {
			g.imports[p.PkgPath] = append(g.imports[p.PkgPath], imported.PkgPath)
			unlinked = append(unlinked, imported)
		}
	}
	packages.Visit([]*packages.Package{main}, nil, add)
	packages.Visit(unlinked, nil, add)
	return g, byPath
}

func below(roots ...*packages.Package) map[string]bool {
	paths := map[string]bool{}
	packages.Visit(roots, nil, func(p *packages.Package) { paths[p.PkgPath] = true })
	return paths
}

func (g initGraph) startOrder(withTask, belowRuntime map[string]bool) []string {
	withoutTask := map[string]bool{}
	for path := range g.imports {
		withoutTask[path] = !withTask[path]
	}
	order := g.goOrder(withoutTask)
	afterRuntime := slices.DeleteFunc(g.goOrder(withTask), func(path string) bool {
		if belowRuntime[path] {
			order = append(order, path)
		}
		return belowRuntime[path]
	})
	return append(order, afterRuntime...)
}

func (t *translator) packagesToStart(main *packages.Package, startsMaps bool) ([]string, error) {
	g, byPath := newInitGraph(main, t.printing.fmtOf)
	startedByRuntime := map[string]bool{}
	if startsMaps {
		startedByRuntime = below(t.runtimeSources...)
	}
	starts := map[string]bool{}
	packages.Visit([]*packages.Package{main}, translatesImports, func(p *packages.Package) {
		starts[p.PkgPath] = p != main && translatesImports(p) && !startedByRuntime[p.PkgPath] && len(initOrder(p))+len(initFunctions(p)) > 0
	})
	fromAModule := func(path string) bool { return byPath[path].Module != nil }
	if !slices.ContainsFunc(slices.Collect(maps.Keys(starts)), func(path string) bool { return starts[path] && fromAModule(path) }) {
		return nil, nil
	}
	if !startsMaps {
		for _, path := range t.leftToStartMaps(main, starts) {
			starts[path] = true
		}
	}
	withTask, err := t.withInitTask(g, byPath)
	if err != nil {
		return nil, err
	}
	belowRuntime := map[string]bool{}
	if runtime, ok := byPath["runtime"]; ok {
		belowRuntime = below(runtime)
	}
	order := slices.DeleteFunc(g.startOrder(withTask, belowRuntime), func(path string) bool { return !starts[path] })
	named := func(order []string) []string {
		return startedOnlyByName(order, fromAModule, func(path string) map[string]bool { return startedBy(byPath[path]) })
	}
	if isTestMain(main) {
		afterTesting := slices.Index(order, testingPackage) + 1
		return append(named(order[:afterTesting]), named(order[afterTesting:])...), nil
	}
	return named(order), nil
}

func startedBy(roots ...*packages.Package) map[string]bool {
	paths := map[string]bool{}
	packages.Visit(roots, translatesImports, func(p *packages.Package) { paths[p.PkgPath] = true })
	return paths
}

func startedOnlyByName(order []string, fromAModule func(string) bool, startedBy func(string) map[string]bool) []string {
	var named []string
	started := map[string]bool{}
	for _, path := range slices.Backward(order) {
		if fromAModule(path) {
			started = map[string]bool{}
		} else if started[path] {
			continue
		}
		named = append(named, path)
		maps.Copy(started, startedBy(path))
	}
	slices.Reverse(named)
	return named
}

func initFunctions(p *packages.Package) []*ast.FuncDecl {
	var functions []*ast.FuncDecl
	for _, f := range p.Syntax {
		for _, d := range f.Decls {
			if fd, ok := d.(*ast.FuncDecl); ok && fd.Recv == nil && fd.Name.Name == "init" {
				functions = append(functions, fd)
			}
		}
	}
	return functions
}

func mayHaveInitWork(p *packages.Package) bool {
	return len(initFunctions(p)) > 0 || slices.ContainsFunc(p.Syntax, func(f *ast.File) bool {
		return slices.ContainsFunc(f.Decls, func(d ast.Decl) bool {
			decl, ok := d.(*ast.GenDecl)
			return ok && decl.Tok == token.VAR && slices.ContainsFunc(decl.Specs, func(s ast.Spec) bool { return len(s.(*ast.ValueSpec).Values) > 0 })
		})
	})
}

func (t *translator) withInitTask(g initGraph, byPath map[string]*packages.Package) (map[string]bool, error) {
	with := g.importing(map[string]bool{"runtime": true, g.main: true})
	var undecided []*packages.Package
	for path, p := range byPath {
		if !with[path] && mayHaveInitWork(p) {
			undecided = append(undecided, p)
		}
	}
	if len(undecided) == 0 {
		return with, nil
	}
	if err := t.askForInitTasks(undecided); err != nil {
		return nil, err
	}
	compiled := map[string]bool{"runtime": true, g.main: true}
	for _, p := range undecided {
		compiled[p.PkgPath] = t.initTasks[p.ID]
	}
	return g.importing(compiled), nil
}

func (t *translator) askForInitTasks(undecided []*packages.Package) error {
	unknown := map[string][]*packages.Package{}
	for _, p := range undecided {
		if _, known := t.initTasks[p.ID]; !known {
			unknown[p.ForTest] = append(unknown[p.ForTest], p)
		}
	}
	if t.initTasks == nil {
		t.initTasks = map[string]bool{}
	}
	for tested, built := range unknown {
		var listing []string
		if tested == "" {
			for _, p := range built {
				listing = append(listing, p.PkgPath)
			}
			slices.Sort(listing)
			listing = append([]string{"--"}, listing...)
		} else {
			listing = []string{"-deps", "-test", "--", tested}
		}
		compiled, err := t.compiledWithInitTask(built, listing)
		if err != nil {
			return err
		}
		for _, p := range built {
			t.initTasks[p.ID] = compiled[p.PkgPath]
		}
	}
	return nil
}

func (g initGraph) importing(some map[string]bool) map[string]bool {
	importing := map[string]bool{}
	var visit func(path string) bool
	visit = func(path string) bool {
		if known, ok := importing[path]; ok {
			return known
		}
		importing[path] = some[path]
		for _, imported := range g.imports[path] {
			if visit(imported) {
				importing[path] = true
			}
		}
		return importing[path]
	}
	for path := range g.imports {
		visit(path)
	}
	return importing
}

func (t *translator) compiledWithInitTask(built []*packages.Package, listing []string) (map[string]bool, error) {
	pathOf := map[string]string{}
	for _, p := range built {
		pathOf[p.ID] = p.PkgPath
	}
	env := goEnvironment(t.target, t.build)
	run := func(args ...string) (string, error) {
		cmd := exec.Command("go", args...)
		cmd.Dir, cmd.Env = t.srcDir, env
		out, err := cmd.Output()
		if failed, ok := err.(*exec.ExitError); ok {
			return "", fmt.Errorf("go %s: %w\n%s", args[0], err, failed.Stderr)
		}
		return string(out), err
	}
	listed, err := run(append([]string{"list", "-export", "-f", "{{.ImportPath}}\t{{.Export}}"}, listing...)...)
	if err != nil {
		return nil, err
	}
	archives, packageOf := []string{"tool", "nm"}, map[string]string{}
	for line := range strings.Lines(listed) {
		id, archive, ok := strings.Cut(strings.TrimSpace(line), "\t")
		path, asked := pathOf[id]
		if !asked {
			continue
		}
		if !ok || archive == "" {
			return nil, fmt.Errorf("go list -export gave no compiled package: %s", line)
		}
		packageOf[initTask(path)] = path
		archives = append(archives, archive)
	}
	symbols, err := run(archives...)
	if err != nil {
		return nil, err
	}
	with := map[string]bool{}
	for symbol := range strings.Lines(symbols) {
		if fields := strings.Fields(symbol); len(fields) > 1 && fields[len(fields)-2] != "U" {
			if path, ok := packageOf[fields[len(fields)-1]]; ok {
				with[path] = true
			}
		}
	}
	return with, nil
}

func initTask(path string) string {
	var escaped strings.Builder
	slash := strings.LastIndex(path, "/")
	for i := range len(path) {
		if c := path[i]; c <= ' ' || c == '.' && i > slash || c == '%' || c == '"' || c >= 0x7F {
			fmt.Fprintf(&escaped, "%%%02x", c)
		} else {
			escaped.WriteByte(c)
		}
	}
	return escaped.String() + "..inittask"
}

type readyPackages []string

func (h readyPackages) Len() int           { return len(h) }
func (h readyPackages) Less(i, j int) bool { return initTask(h[i]) < initTask(h[j]) }
func (h readyPackages) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *readyPackages) Push(x any)        { *h = append(*h, x.(string)) }
func (h *readyPackages) Pop() any {
	last := (*h)[len(*h)-1]
	*h = (*h)[:len(*h)-1]
	return last
}

func (g initGraph) goOrder(withTask map[string]bool) []string {
	waitsFor := map[string]int{}
	importedBy := map[string][]string{}
	ready := &readyPackages{}
	for path, imports := range g.imports {
		if !withTask[path] {
			continue
		}
		for _, imported := range imports {
			if withTask[imported] {
				waitsFor[path]++
				importedBy[imported] = append(importedBy[imported], path)
			}
		}
		if waitsFor[path] == 0 {
			heap.Push(ready, path)
		}
	}
	var order []string
	for ready.Len() > 0 {
		next := heap.Pop(ready).(string)
		order = append(order, next)
		for _, path := range importedBy[next] {
			if waitsFor[path]--; waitsFor[path] == 0 {
				heap.Push(ready, path)
			}
		}
	}
	return order
}
