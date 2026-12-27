package main

import (
	"container/heap"
	"fmt"
	"go/ast"
	"go/token"
	"os/exec"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

type initGraph struct {
	main    string
	imports map[string][]string
	starts  map[string][]string
	program map[string]bool
}

func (t *translator) initGraph(main *packages.Package) (g initGraph, byPath map[string]*packages.Package, startedAlready map[string]bool) {
	g = initGraph{main: main.PkgPath, imports: map[string][]string{}, starts: map[string][]string{}, program: map[string]bool{}}
	byPath, startedAlready = map[string]*packages.Package{}, map[string]bool{}
	started := func(p *packages.Package) { startedAlready[p.PkgPath] = true }
	packages.Visit(t.runtimeSources, nil, started)
	packages.Visit([]*packages.Package{main}, nil, func(p *packages.Package) {
		if p.PkgPath == "unsafe" {
			return
		}
		if p.PkgPath == "runtime" {
			packages.Visit([]*packages.Package{p}, nil, started)
		}
		byPath[p.PkgPath] = p
		g.imports[p.PkgPath] = nil
		for _, imported := range p.Imports {
			if imported.PkgPath != "unsafe" {
				g.imports[p.PkgPath] = append(g.imports[p.PkgPath], imported.PkgPath)
			}
		}
		slices.Sort(g.imports[p.PkgPath])
		if !rules.NativePackage(p.PkgPath) {
			g.starts[p.PkgPath] = g.imports[p.PkgPath]
		}
		if p.Module != nil || p == main {
			g.program[p.PkgPath] = true
		}
	})
	return g, byPath, startedAlready
}

func (t *translator) startedFirst(main *packages.Package) ([]string, error) {
	g, byPath, startedAlready := t.initGraph(main)
	if len(g.program) == 1 {
		return nil, nil
	}
	starting := map[string]bool{}
	packages.Visit([]*packages.Package{main}, translatesImports, func(p *packages.Package) {
		if g.program[p.PkgPath] {
			starting[p.PkgPath] = true
		} else if translatesImports(p) && !startedAlready[p.PkgPath] && p.PkgPath != "unsafe" {
			starting[p.PkgPath] = len(initOrder(p))+len(initFunctions(p)) > 0
		}
	})
	withTask, err := t.withInitTask(g, byPath)
	if err != nil {
		return nil, err
	}
	return g.startedFirst(slices.DeleteFunc(g.goOrder(withTask), func(path string) bool { return !starting[path] })), nil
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
	var undecided []string
	for path, p := range byPath {
		if !with[path] && mayHaveInitWork(p) {
			undecided = append(undecided, path)
		}
	}
	if len(undecided) == 0 {
		return with, nil
	}
	slices.Sort(undecided)
	compiled, err := t.compiledWithInitTask(undecided)
	if err != nil {
		return nil, err
	}
	compiled["runtime"], compiled[g.main] = true, true
	return g.importing(compiled), nil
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

func (t *translator) compiledWithInitTask(paths []string) (map[string]bool, error) {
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
	listed, err := run(append([]string{"list", "-export", "-f", "{{.ImportPath}}\t{{.Export}}", "--"}, paths...)...)
	if err != nil {
		return nil, err
	}
	archives, packageOf := []string{"tool", "nm"}, map[string]string{}
	for line := range strings.Lines(listed) {
		path, archive, ok := strings.Cut(strings.TrimSpace(line), "\t")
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

func (g initGraph) depthFirst(first []string) []string {
	started := map[string]bool{}
	var order []string
	var start func(path string)
	start = func(path string) {
		if started[path] {
			return
		}
		started[path] = true
		for _, imported := range g.starts[path] {
			start(imported)
		}
		order = append(order, path)
	}
	for _, path := range first {
		start(path)
	}
	start(g.main)
	return order
}

func (g initGraph) startedFirst(goOrder []string) []string {
	matters := map[string]bool{}
	for _, path := range goOrder {
		matters[path] = true
	}
	aroundTheProgramsOwn := func(order []string) string {
		var b strings.Builder
		var between []string
		for _, path := range order {
			if !matters[path] {
				continue
			}
			if !g.program[path] {
				between = append(between, path)
				continue
			}
			slices.Sort(between)
			fmt.Fprintf(&b, "%s\n%s\n", strings.Join(between, " "), path)
			between = nil
		}
		return b.String()
	}
	wanted := aroundTheProgramsOwn(goOrder)
	first := slices.DeleteFunc(slices.Clone(goOrder), func(path string) bool { return path == g.main })
	if got := aroundTheProgramsOwn(g.depthFirst(first)); got != wanted {
		panic(fmt.Sprintf("go2rust-rules: packages cannot start in Go's order:\n%s\nnot\n%s", got, wanted))
	}
	for i := len(first) - 1; i >= 0; i-- {
		if without := slices.Concat(first[:i], first[i+1:]); aroundTheProgramsOwn(g.depthFirst(without)) == wanted {
			first = without
		}
	}
	return first
}
