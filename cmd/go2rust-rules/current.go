package main

import (
	"bytes"
	"crypto/sha256"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"slices"
	"sort"
	"strings"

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

func reusable(p *packages.Package) bool {
	if p.Module != nil || p.Name == "main" || len(p.CompiledGoFiles) == 0 || rules.NativePackage(p.PkgPath) {
		return false
	}
	for _, f := range p.CompiledGoFiles {
		src, _ := parsedSources.Load(f)
		if text, parsed := src.([]byte); !parsed || bytes.Contains(text, []byte("//go:embed")) {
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

func packageKeys(roots []*packages.Package, target string, pushed map[string]string) map[string]string {
	keys := map[string]string{}
	packages.Visit(roots, nil, func(p *packages.Package) {
		h := sha256.New()
		fmt.Fprintf(h, "package %s for %s\n", p.PkgPath, target)
		for _, f := range p.CompiledGoFiles {
			src, _ := parsedSources.Load(f)
			text, _ := src.([]byte)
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
			from := linkedPackage(pushed[declared])
			if linkedPackage(declared) == p.PkgPath && p.Imports[from] != nil && !rules.NativePackage(from) {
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

func (t *translator) plan(roots []*packages.Package) {
	read := packageKeys(roots, t.target, t.pushed)
	t.planned = map[string]string{}
	packages.Visit(roots, translatesImports, func(p *packages.Package) {
		if rules.NativePackage(p.PkgPath) || p.PkgPath == "unsafe" {
			return
		}
		t.planned[p.PkgPath] = ""
		if reusable(p) {
			t.planned[p.PkgPath] = t.crateKey(p.PkgPath, read[p.PkgPath])
		}
	})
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

func translationSettings(translator string, formatter formatterProgram) string {
	return "translator " + translator + "\nformatter " + formatter.version
}

func keyEntries(targets, keys []string) []string {
	if slices.Contains(keys, "") {
		return nil
	}
	entries := make([]string, len(keys))
	for i, key := range keys {
		entries[i] = targets[i] + " " + key
	}
	sort.Strings(entries)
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
