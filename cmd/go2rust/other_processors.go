package main

import (
	"go/ast"
	"go/build"
	"go/build/constraint"
	"go/parser"
	"go/token"
	"go/types"
	"io"
	"maps"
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
	path      string
	text      []byte
	name      string
	bodiless  map[string]string
	bodied    map[string]string
	imports   []string
	holdsMore bool
}

func readSourceFile(path string) (*sourceFile, error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	parsed, err := parser.ParseFile(token.NewFileSet(), path, text, parser.ParseComments|parser.SkipObjectResolution)
	if err != nil {
		return nil, err
	}
	f := &sourceFile{path: path, text: text, name: parsed.Name.Name, bodiless: map[string]string{}, bodied: map[string]string{}}
	for _, d := range parsed.Decls {
		fd, ok := d.(*ast.FuncDecl)
		switch {
		case !ok:
			f.holdsMore = f.holdsMore || d.(*ast.GenDecl).Tok != token.IMPORT
		case fd.Recv != nil || fd.Name.Name == "init" || fd.Name.Name == "_":
			f.holdsMore = true
		case fd.Body == nil:
			f.bodiless[fd.Name.Name] = signatureOf(fd)
		default:
			f.bodied[fd.Name.Name] = signatureOf(fd)
		}
	}
	for _, imported := range parsed.Imports {
		path, err := strconv.Unquote(imported.Path.Value)
		if err != nil {
			return nil, err
		}
		f.imports = append(f.imports, path)
	}
	for _, group := range parsed.Comments {
		for _, c := range group.List {
			if _, linked := rules.Linkname(c.Text); linked {
				f.holdsMore = true
			}
		}
	}
	return f, nil
}

func signatureOf(fd *ast.FuncDecl) string {
	typesOf := func(fields *ast.FieldList) string {
		var listed []string
		if fields != nil {
			for _, field := range fields.List {
				for range max(1, len(field.Names)) {
					listed = append(listed, types.ExprString(field.Type))
				}
			}
		}
		return "(" + strings.Join(listed, ", ") + ")"
	}
	return typesOf(fd.Type.TypeParams) + typesOf(fd.Type.Params) + typesOf(fd.Type.Results)
}

func (f *sourceFile) givesOnlyBodiesFor(declared *sourceFile, p *packages.Package) bool {
	return !f.holdsMore && !declared.holdsMore && len(f.bodiless) == 0 && len(declared.bodied) == 0 && maps.Equal(f.bodied, declared.bodiless) &&
		!slices.ContainsFunc(f.imports, func(path string) bool { return path != "unsafe" && p.Imports[path] == nil }) &&
		!slices.ContainsFunc(declared.imports, func(path string) bool { return path != "unsafe" && !slices.Contains(f.imports, path) })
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
	if other, swapped := s[filename]; swapped {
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
		listed := slices.Clone(files)
		for i, file := range files {
			if other, swapped := s[file]; swapped {
				listed[i] = other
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
	})
}

func filesForAnotherProcessor(p *packages.Package, target string, tags, lacking []string) (swappedFiles, error) {
	var declaring, ignored []*sourceFile
	for _, group := range []struct {
		paths []string
		files *[]*sourceFile
	}{{p.GoFiles, &declaring}, {p.IgnoredFiles, &ignored}} {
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
	declaring = slices.DeleteFunc(declaring, func(f *sourceFile) bool {
		return !slices.ContainsFunc(lacking, func(name string) bool { _, declared := f.bodiless[name]; return declared })
	})
	goos, goarch, _ := strings.Cut(target, "/")
	for _, other := range []string{"riscv64", "loong64", "ppc64le", "mips64le", "arm64", "amd64"} {
		if other == goarch {
			continue
		}
		swapped := swappedFiles{}
		for _, f := range declaring {
			at := slices.IndexFunc(ignored, func(candidate *sourceFile) bool {
				return candidate.name == p.Name && candidate.givesOnlyBodiesFor(f, p) &&
					builtFor(goos, other, tags, candidate.path, string(candidate.text)) && builtFor(goos, goarch, tags, candidate.path, withoutConstraint(candidate.text))
			})
			if at >= 0 && !builtFor(goos, other, tags, f.path, string(f.text)) {
				swapped[f.path] = ignored[at].path
			}
		}
		if len(swapped) == len(declaring) {
			return swapped, nil
		}
	}
	return nil, nil
}
