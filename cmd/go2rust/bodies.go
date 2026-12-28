package main

import (
	"errors"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"maps"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

const plainGo = "noasm"

func functionsLackingABody(pkgs []*packages.Package, rt string) (map[*packages.Package][]string, error) {
	lacking := map[*packages.Package][]string{}
	var errs []error
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		if p.Module == nil {
			return
		}
		inAssembly, err := assemblyOf(p)
		if err != nil {
			errs = append(errs, err)
			return
		}
		if len(inAssembly.functions) == 0 {
			return
		}
		for _, file := range p.GoFiles {
			f, err := parser.ParseFile(token.NewFileSet(), file, nil, parser.SkipObjectResolution)
			if err != nil {
				continue
			}
			for fd := range functionsDeclaredOnly(f) {
				name := fd.Name.Name
				if inAssembly.functions["·"+name] && inAssembly.goFunctionBehind(name, p.PkgPath) == "" && !runtimeHas(rt, p.PkgPath, name) {
					lacking[p] = append(lacking[p], name)
				}
			}
		}
	})
	return lacking, errors.Join(errs...)
}

func functionsDeclaredOnly(f *ast.File) func(func(*ast.FuncDecl) bool) {
	return func(yield func(*ast.FuncDecl) bool) {
		for _, d := range f.Decls {
			if fd, ok := d.(*ast.FuncDecl); ok && fd.Recv == nil && fd.Body == nil && !yield(fd) {
				return
			}
		}
	}
}

func withOtherFiles(before, after []*packages.Package) []string {
	files := map[string][]string{}
	packages.Visit(before, nil, func(p *packages.Package) { files[p.PkgPath] = p.GoFiles })
	var other []string
	packages.Visit(after, nil, func(p *packages.Package) {
		if had, ok := files[p.PkgPath]; ok && !slices.Equal(had, p.GoFiles) {
			other = append(other, p.PkgPath)
		}
	})
	return other
}

func linkedVariables(f *ast.File, from packageDirectives) map[string]string {
	linked := map[string]string{}
	for _, d := range f.Decls {
		decl, ok := d.(*ast.GenDecl)
		if !ok || decl.Tok != token.VAR {
			continue
		}
		for _, s := range decl.Specs {
			for _, n := range s.(*ast.ValueSpec).Names {
				if target, ok := rules.LinknameTarget(from.linknames[n.Name], n.Name); ok {
					linked[n.Name] = target
				}
			}
		}
	}
	return linked
}

func reportPlainGo(translators []*translator) {
	tagged, swapped := map[string]bool{}, map[string]bool{}
	for _, t := range translators {
		for _, path := range t.plainGo {
			tagged[path] = true
		}
		for _, path := range t.otherProcessors {
			swapped[path] = true
		}
	}
	var used []string
	if len(tagged) > 0 {
		used = append(used, fmt.Sprintf("used the build tag %s, which replaces assembly with Go, for %s", plainGo, strings.Join(slices.Sorted(maps.Keys(tagged)), ", ")))
	}
	if len(swapped) > 0 {
		used = append(used, "used the Go code for other processors, in place of assembly, for "+strings.Join(slices.Sorted(maps.Keys(swapped)), ", "))
	}
	if len(used) > 0 {
		fmt.Fprintf(os.Stderr, "go2rust: %s\n", strings.Join(used, "; "))
	}
}

func runtimeHas(rt, path, name string) bool {
	if !token.IsIdentifier(name) {
		return true
	}
	module := filepath.Join(rt, "src", "native", rules.NativeModule(path))
	files, _ := filepath.Glob(module + "_*.rs")
	defined := regexp.MustCompile(`\b(?:fn|static|const) ` + name + `\b|\bpub use [^;]*\b` + name + `\b`)
	return slices.ContainsFunc(append(files, module+".rs"), func(file string) bool {
		text, err := os.ReadFile(file)
		return err == nil && defined.Match(text)
	})
}

func (t *translator) missingFromTheRuntime(roots []*packages.Package) (map[string]bool, error) {
	without := map[string]bool{}
	var reached []string
	links := map[string]string{}
	var all []*packages.Package
	packages.Visit(roots, nil, func(p *packages.Package) { all = append(all, p) })
	for _, p := range all {
		if p.Module == nil && p.Name != "main" {
			continue
		}
		inAssembly, err := assemblyOf(p)
		if err != nil {
			return nil, err
		}
		from := directivesIn(p)
		for _, f := range p.Syntax {
			for fd := range functionsDeclaredOnly(f) {
				function := p.PkgPath + "." + fd.Name.Name
				implemented := t.implementation(p, inAssembly, from, fd)
				if native, ok := strings.CutPrefix(implemented, rules.RuntimeFunction); ok {
					links[function] = native
					without[function] = !runtimeHas(t.rt, linkedPackage(native), strings.TrimPrefix(native, linkedPackage(native)+"."))
				} else {
					without[function] = implemented == "" && !t.hasLinkname(p, fd) && !runtimeHas(t.rt, p.PkgPath, fd.Name.Name)
				}
			}
			for name, target := range linkedVariables(f, from) {
				if native := nativeOfTheRuntime(p, target); native != "" {
					links[p.PkgPath+"."+name] = native
					without[p.PkgPath+"."+name] = !runtimeHas(t.rt, linkedPackage(native), strings.TrimPrefix(native, linkedPackage(native)+"."))
				}
			}
		}
		linked, err := linkedNames(p)
		if err != nil {
			return nil, err
		}
		for _, l := range linked {
			reached = append(reached, l.name)
		}
	}
	maps.DeleteFunc(without, func(_ string, lacking bool) bool { return !lacking })
	if len(without) == 0 {
		return without, nil
	}
	named := t.reachableFrom(all, reached)
	var needed []string
	for _, function := range slices.Sorted(maps.Keys(without)) {
		if !named[function] {
			continue
		}
		if to := links[function]; to != "" {
			function += ", which links to " + to
		}
		needed = append(needed, "\n\t"+function)
	}
	if len(needed) > 0 {
		return nil, fmt.Errorf("the program uses functions without a Go body for %s, or variables linked to the runtime, that the runtime library does not have:%s", t.target, strings.Join(needed, ""))
	}
	return without, nil
}

func (t *translator) reachableFrom(pkgs []*packages.Package, reached []string) map[string]bool {
	const alwaysReached = ""
	names := map[string][]string{}
	for _, p := range pkgs {
		info := t.infos[p.Types]
		if info == nil {
			continue
		}
		for _, f := range p.Syntax {
			for _, d := range f.Decls {
				within := alwaysReached
				if fd, ok := d.(*ast.FuncDecl); ok && fd.Recv == nil && !fd.Name.IsExported() && fd.Name.Name != "init" && fd.Name.Name != "main" && fd.Name.Name != "_" {
					within = p.PkgPath + "." + fd.Name.Name
				}
				ast.Inspect(d, func(n ast.Node) bool {
					if id, ok := n.(*ast.Ident); ok {
						if object := info.Uses[id]; object != nil && object.Pkg() != nil && object.Parent() == object.Pkg().Scope() {
							from := object.Pkg().Path()
							if object.Pkg() == p.Types {
								from = p.PkgPath
							}
							names[within] = append(names[within], from+"."+object.Name())
						}
					}
					return true
				})
			}
		}
	}
	reachable := map[string]bool{}
	for next := append(reached, alwaysReached); len(next) > 0; {
		function := next[len(next)-1]
		next = next[:len(next)-1]
		if !reachable[function] {
			reachable[function] = true
			next = append(next, names[function]...)
		}
	}
	return reachable
}
