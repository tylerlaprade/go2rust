package main

import (
	"bytes"
	"crypto/sha256"
	"errors"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"io"
	"os"
	"path/filepath"
	"slices"
	"sort"
	"strings"
	"sync"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

const keyLine = "go2rust-key "

func translatorHash() (string, error) {
	path, err := os.Executable()
	if err != nil {
		return "", err
	}
	f, err := os.Open(path)
	if err != nil {
		return "", err
	}
	defer f.Close()
	h := sha256.New()
	if _, err := io.Copy(h, f); err != nil {
		return "", err
	}
	return fmt.Sprintf("%x", h.Sum(nil)), nil
}

func goFiles(p *packages.Package) []string {
	if p.PkgPath == "unsafe" {
		return nil
	}
	if len(p.CompiledGoFiles) > 0 {
		return p.CompiledGoFiles
	}
	return p.GoFiles
}

type sourceReader func(file string) ([]byte, bool)

func (t *translator) parsedSource(file string) ([]byte, bool) {
	src, _ := t.parsed.Load(file)
	text, parsed := src.([]byte)
	return text, parsed
}

type listing struct {
	fset            *token.FileSet
	sources, syntax sync.Map
}

func (l *listing) source(file string) ([]byte, bool) {
	if text, read := l.sources.Load(file); read {
		return text.([]byte), true
	}
	text, err := os.ReadFile(file)
	if err != nil {
		return nil, false
	}
	l.sources.Store(file, text)
	return text, true
}

func reusable(p *packages.Package, source sourceReader) bool {
	if p.Module != nil || p.Name == "main" || len(goFiles(p)) == 0 || rules.NativePackage(p.PkgPath) {
		return false
	}
	for _, f := range goFiles(p) {
		if text, read := source(f); !read || bytes.Contains(text, []byte("//go:embed")) {
			return false
		}
	}
	return true
}

func linkedPackage(symbol string) string {
	slash := strings.LastIndex(symbol, "/")
	dot := strings.Index(symbol[slash+1:], ".")
	if dot < 0 {
		return ""
	}
	return symbol[:slash+1+dot]
}

func packageKeys(roots []*packages.Package, target string, pushed map[string]string, source sourceReader) map[string]string {
	keys := map[string]string{}
	packages.Visit(roots, nil, func(p *packages.Package) {
		h := sha256.New()
		fmt.Fprintf(h, "package %s for %s\n", p.PkgPath, target)
		for _, f := range goFiles(p) {
			text, _ := source(f)
			fmt.Fprintf(h, "file %s %x\n", f, sha256.Sum256(text))
		}
		imports := make([]string, 0, len(p.Imports))
		for _, imp := range p.Imports {
			imports = append(imports, imp.PkgPath+" "+keys[imp.PkgPath])
		}
		sort.Strings(imports)
		for _, imp := range imports {
			fmt.Fprintf(h, "import %s\n", imp)
		}
		for _, declared := range sortedPaths(pushed) {
			if linkedPackage(declared) == p.PkgPath {
				fmt.Fprintf(h, "pushed %s %s\n", declared, pushed[declared])
			}
		}
		keys[p.PkgPath] = fmt.Sprintf("%x", h.Sum(nil))
	})
	return keys
}

func translatesImports(p *packages.Package) bool {
	return !rules.NativePackage(p.PkgPath)
}

func (t *translator) crateKeys(roots []*packages.Package, pushed map[string]string, source sourceReader) map[string]string {
	read := packageKeys(roots, t.target, pushed, source)
	keys := map[string]string{}
	packages.Visit(roots, translatesImports, func(p *packages.Package) {
		if rules.NativePackage(p.PkgPath) || len(goFiles(p)) == 0 {
			return
		}
		keys[p.PkgPath] = ""
		if reusable(p, source) {
			keys[p.PkgPath] = t.crateKey(p.PkgPath, read[p.PkgPath])
		}
	})
	return keys
}

func (l *listing) parseLinked(graph []*packages.Package) error {
	var problems []error
	packages.Visit(graph, nil, func(p *packages.Package) {
		p.Types = types.NewPackage(p.PkgPath, p.Name)
		linked := false
		for _, file := range goFiles(p) {
			text, _ := l.source(file)
			linked = linked || bytes.Contains(text, []byte("//go:linkname"))
		}
		if !linked {
			return
		}
		for _, file := range goFiles(p) {
			if parsed, ok := l.syntax.Load(file); ok {
				p.Syntax = append(p.Syntax, parsed.(*ast.File))
				continue
			}
			text, _ := l.source(file)
			parsed, err := parser.ParseFile(l.fset, file, text, parser.ParseComments|parser.SkipObjectResolution)
			if err != nil {
				problems = append(problems, err)
				continue
			}
			l.syntax.Store(file, parsed)
			p.Syntax = append(p.Syntax, parsed)
		}
	})
	return errors.Join(problems...)
}

func (t *translator) plan(graph []*packages.Package, l *listing) error {
	if err := l.parseLinked(graph); err != nil {
		return err
	}
	if err := importLinked(graph); err != nil {
		return err
	}
	t.planned = t.crateKeys(graph, pushedLinknames(graph), l.source)
	return nil
}

func (t *translator) crateKey(path, read string) string {
	dir := filepath.Join(t.cache, rules.CrateName(path))
	h := sha256.New()
	fmt.Fprintf(h, "%s\nruntime %s\n", t.settings, relPath(dir, t.rt))
	for _, adapted := range sortedPaths(t.adapters) {
		fmt.Fprintf(h, "adapter %s %s\n", adapted, relPath(dir, t.adapters[adapted]))
	}
	fmt.Fprintf(h, "read %s\n", read)
	return fmt.Sprintf("%x", h.Sum(nil))
}

func translationSettings(translator string, formatter formatterProgram, sums *fusedSums, addressed addressedVariables) string {
	return "translator " + translator + "\nformatter " + formatter.version + fmt.Sprintf("\nsums %x", sha256.Sum256([]byte(sums.text))) + "\naddressed variables " + string(addressed)
}

func keyEntries(targets, keys []string) []string {
	if slices.Contains(keys, "") {
		return nil
	}
	entries := make([]string, len(keys))
	for i, key := range keys {
		entries[i] = targets[i] + " " + key
	}
	return entries
}

func currentCrates(translators []*translator) map[string]bool {
	targets, keys := map[string][]string{}, map[string][]string{}
	for _, t := range translators {
		for path, key := range t.planned {
			dir := filepath.Join(t.cache, rules.CrateName(path))
			targets[dir] = append(targets[dir], t.target)
			keys[dir] = append(keys[dir], key)
		}
	}
	current := map[string]bool{}
	for dir := range keys {
		wanted := keyEntries(targets[dir], keys[dir])
		recorded, index := readSourcesIndex(dir)
		current[dir] = wanted != nil && slices.Equal(recorded, wanted) && index["Cargo.toml"].written != ""
		for name, entry := range index {
			current[dir] = current[dir] && entry.holds(dir, name)
		}
	}
	return current
}
