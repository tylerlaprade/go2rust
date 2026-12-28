package main

import (
	"go/ast"
	"go/build"
	"go/build/constraint"
	"go/parser"
	"go/token"
	"io"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"sync"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

type sourceFile struct {
	path       string
	text       []byte
	name       string
	declares   map[string]bool
	mustRemain map[string]bool
	uses       map[string]bool
	bodiless   []string
	imports    []string
}

func readSourceFile(path string) (*sourceFile, error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	parsed, err := parser.ParseFile(token.NewFileSet(), path, text, parser.ParseComments)
	if err != nil {
		return nil, err
	}
	f := &sourceFile{path: path, text: text, name: parsed.Name.Name, declares: map[string]bool{}, mustRemain: map[string]bool{}, uses: map[string]bool{}}
	declare := func(name *ast.Ident) {
		if name.Name != "_" && name.Name != "init" {
			f.declares[name.Name] = true
			f.mustRemain[name.Name] = name.IsExported()
		}
	}
	for _, d := range parsed.Decls {
		switch d := d.(type) {
		case *ast.FuncDecl:
			if d.Recv != nil {
				method := receiverName(d) + "." + d.Name.Name
				f.declares[method], f.mustRemain[method] = true, true
				continue
			}
			declare(d.Name)
			if d.Body == nil {
				f.bodiless = append(f.bodiless, d.Name.Name)
			}
		case *ast.GenDecl:
			for _, s := range d.Specs {
				switch s := s.(type) {
				case *ast.TypeSpec:
					declare(s.Name)
				case *ast.ValueSpec:
					for _, name := range s.Names {
						declare(name)
					}
				}
			}
		}
	}
	for _, imported := range parsed.Imports {
		path, err := strconv.Unquote(imported.Path.Value)
		if err != nil {
			return nil, err
		}
		f.imports = append(f.imports, path)
	}
	for _, name := range parsed.Unresolved {
		f.uses[name.Name] = true
	}
	for _, group := range parsed.Comments {
		for _, c := range group.List {
			if fields, ok := rules.Linkname(c.Text); ok && f.declares[fields[0]] {
				f.mustRemain[fields[0]] = true
			}
		}
	}
	return f, nil
}

func receiverName(d *ast.FuncDecl) string {
	var name string
	ast.Inspect(d.Recv.List[0].Type, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok && name == "" {
			name = id.Name
		}
		return name == ""
	})
	return name
}

func withoutConstraint(text []byte) string {
	lines := strings.Split(string(text), "\n")
	for i, line := range lines {
		if strings.HasPrefix(line, "package ") {
			break
		}
		if constraint.IsGoBuild(line) || constraint.IsPlusBuild(line) {
			lines[i] = ""
		}
	}
	return strings.Join(lines, "\n")
}

func builtFor(goos, goarch string, tags []string, path, text string) bool {
	context := build.Default
	context.GOOS, context.GOARCH, context.CgoEnabled = goos, goarch, false
	context.BuildTags = tags
	context.ToolTags = slices.DeleteFunc(slices.Clone(context.ToolTags), func(tag string) bool {
		return !strings.HasPrefix(tag, "goexperiment.")
	})
	context.OpenFile = func(string) (io.ReadCloser, error) { return io.NopCloser(strings.NewReader(text)), nil }
	built, err := context.MatchFile(filepath.Split(path))
	return err == nil && built
}

type swappedFiles map[string]string

func (s swappedFiles) parse(fset *token.FileSet, filename string, src []byte, parsed *sync.Map) (*ast.File, error) {
	other, swapped := s[filename]
	if swapped && other == "" {
		return parser.ParseFile(fset, filename, src, parser.PackageClauseOnly)
	}
	if swapped {
		text, err := os.ReadFile(other)
		if err != nil {
			return nil, err
		}
		filename, src = other, text
	}
	parsed.Store(filename, src)
	return parser.ParseFile(fset, filename, src, parser.AllErrors|parser.ParseComments)
}

func (s swappedFiles) list(pkgs []*packages.Package) {
	if len(s) == 0 {
		return
	}
	instead := func(files []string) []string {
		var listed []string
		for _, file := range files {
			if other, swapped := s[file]; !swapped {
				listed = append(listed, file)
			} else if other != "" {
				listed = append(listed, other)
			}
		}
		slices.Sort(listed)
		return listed
	}
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		if !slices.ContainsFunc(p.GoFiles, func(file string) bool { _, swapped := s[file]; return swapped }) {
			return
		}
		had := p.GoFiles
		p.GoFiles, p.CompiledGoFiles = instead(p.GoFiles), instead(p.CompiledGoFiles)
		p.IgnoredFiles = slices.DeleteFunc(append(p.IgnoredFiles, had...), func(file string) bool { return slices.Contains(p.GoFiles, file) })
		p.Syntax = slices.DeleteFunc(p.Syntax, func(f *ast.File) bool {
			other, swapped := s[p.Fset.Position(f.Package).Filename]
			return swapped && other == ""
		})
	})
}

func filesForAnotherProcessor(p *packages.Package, target string, tags, lacking []string) (swappedFiles, error) {
	var active, ignored []*sourceFile
	for _, group := range []struct {
		paths []string
		files *[]*sourceFile
	}{{p.GoFiles, &active}, {p.IgnoredFiles, &ignored}} {
		for _, path := range group.paths {
			if !strings.HasSuffix(path, ".go") || strings.HasSuffix(path, "_test.go") {
				continue
			}
			f, err := readSourceFile(path)
			if err != nil {
				return nil, err
			}
			*group.files = append(*group.files, f)
		}
	}
	goos, goarch, _ := strings.Cut(target, "/")
	for _, other := range []string{"riscv64", "loong64", "ppc64le", "mips64le", "arm64", "amd64"} {
		if other == goarch {
			continue
		}
		candidates := slices.DeleteFunc(slices.Clone(ignored), func(f *sourceFile) bool {
			return f.name != p.Name || !builtFor(goos, other, tags, f.path, string(f.text)) || !builtFor(goos, goarch, tags, f.path, withoutConstraint(f.text))
		})
		dropped, added := swapFor(active, candidates, lacking)
		if len(added) > len(dropped) || slices.ContainsFunc(added, func(f *sourceFile) bool {
			return len(f.bodiless) > 0 || slices.ContainsFunc(f.imports, func(path string) bool { return path != "unsafe" && p.Imports[path] == nil })
		}) || slices.ContainsFunc(dropped, func(f *sourceFile) bool { return builtFor(goos, other, tags, f.path, string(f.text)) }) {
			continue
		}
		if losesAName(active, dropped, added) {
			continue
		}
		swapped := swappedFiles{}
		for i, f := range dropped {
			swapped[f.path] = ""
			if i < len(added) {
				swapped[f.path] = added[i].path
			}
		}
		return swapped, nil
	}
	return nil, nil
}

func declaredIn(files []*sourceFile, name string) bool {
	return slices.ContainsFunc(files, func(f *sourceFile) bool { return f.declares[name] })
}

func usedIn(files []*sourceFile, name string) bool {
	return slices.ContainsFunc(files, func(f *sourceFile) bool { return f.uses[name] })
}

func except(files, without []*sourceFile) []*sourceFile {
	return slices.DeleteFunc(slices.Clone(files), func(f *sourceFile) bool { return slices.Contains(without, f) })
}

func swapFor(active, candidates []*sourceFile, lacking []string) (dropped, added []*sourceFile) {
	for _, f := range active {
		if slices.ContainsFunc(f.bodiless, func(name string) bool { return slices.Contains(lacking, name) }) {
			dropped = append(dropped, f)
		}
	}
	for changed := true; changed; {
		changed = false
		for _, candidate := range except(candidates, added) {
			files := append(except(active, dropped), added...)
			for name := range candidate.declares {
				if (declaredIn(dropped, name) || usedIn(files, name)) && !declaredIn(files, name) {
					added, changed = append(added, candidate), true
					break
				}
			}
		}
		for _, f := range except(active, dropped) {
			for name := range f.declares {
				if declaredIn(added, name) {
					dropped, changed = append(dropped, f), true
					break
				}
			}
		}
	}
	return dropped, added
}

func losesAName(active, dropped, added []*sourceFile) bool {
	files := append(except(active, dropped), added...)
	for _, f := range dropped {
		for name := range f.declares {
			if (f.mustRemain[name] || usedIn(files, name)) && !declaredIn(files, name) {
				return true
			}
		}
	}
	return false
}
