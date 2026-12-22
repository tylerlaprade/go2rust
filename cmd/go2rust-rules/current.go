package main

import (
	"bytes"
	"crypto/sha256"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"sort"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

const crateKeyFile = ".go2rust-key"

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

func packageKeys(roots []*packages.Package, target string, pushed map[string]string) (map[string]string, map[string]bool) {
	keys, reused := map[string]string{}, map[string]bool{}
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
		reused[p.PkgPath] = reusable(p)
	})
	return keys, reused
}

func crateKeys(translators []*translator, translator string) map[string]string {
	first := translators[0]
	paths := map[string]string{}
	for _, t := range translators {
		for path, reused := range t.reused {
			if reused {
				paths[path] = ""
			}
		}
	}
	keys := map[string]string{}
	for _, path := range sortedPaths(paths) {
		dir := filepath.Join(first.cache, rules.CrateName(path))
		h := sha256.New()
		fmt.Fprintf(h, "translator %s\nruntime %s\n", translator, relPath(dir, first.rt))
		for _, adapted := range sortedPaths(first.adapters) {
			fmt.Fprintf(h, "adapter %s %s\n", adapted, relPath(dir, first.adapters[adapted]))
		}
		for _, t := range translators {
			key, loaded := t.keys[path]
			if loaded && !t.reused[path] {
				h = nil
				break
			}
			fmt.Fprintf(h, "%s %s\n", t.target, key)
		}
		if h != nil {
			keys[dir] = fmt.Sprintf("%x", h.Sum(nil))
		}
	}
	return keys
}

func currentCrates(keys map[string]string) map[string]bool {
	current := map[string]bool{}
	for dir, key := range keys {
		if written, err := os.ReadFile(filepath.Join(dir, crateKeyFile)); err == nil && string(written) == key {
			current[dir] = true
		}
	}
	return current
}

func forgetCrateKey(dir string) error {
	if err := os.Remove(filepath.Join(dir, crateKeyFile)); err != nil && !os.IsNotExist(err) {
		return err
	}
	return nil
}

func recordCrateKey(dir, key string) error {
	unfinished, err := os.CreateTemp(dir, crateKeyFile+".*")
	if err != nil {
		return err
	}
	if _, err := unfinished.WriteString(key); err != nil {
		unfinished.Close()
		os.Remove(unfinished.Name())
		return err
	}
	if err := unfinished.Close(); err != nil {
		os.Remove(unfinished.Name())
		return err
	}
	return os.Rename(unfinished.Name(), filepath.Join(dir, crateKeyFile))
}
