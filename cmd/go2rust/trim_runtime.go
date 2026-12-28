package main

import (
	"bytes"
	"crypto/sha256"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
)

func withoutTests(manifest []byte) []byte {
	var kept []string
	for _, section := range strings.SplitAfter(string(manifest), "\n\n") {
		if !strings.Contains("\n"+section, "\n[[test]]") && !strings.Contains(section, "dev-dependencies]\n") {
			kept = append(kept, section)
		}
	}
	return []byte(strings.TrimRight(strings.Join(kept, ""), "\n") + "\n")
}

var (
	namedNatives   = regexp.MustCompile(`\b(?:native|super)::(?:\{([^}]*)\}|(\w+))`)
	declaresNative = regexp.MustCompile(`(?m)^(?:#\[cfg\([^\n]*\)\]\n)?(?:pub )?mod (\w+);\n`)
)

const implementsTraits = "methods"

func nativesNamed(rust []byte) []string {
	var names []string
	for _, m := range namedNatives.FindAllSubmatch(rust, -1) {
		for name := range strings.SplitSeq(string(m[1])+string(m[2]), ",") {
			name, _, _ = strings.Cut(strings.TrimSpace(name), "::")
			names = append(names, name)
		}
	}
	return names
}

func trimRuntime(top, runtime string) error {
	natives := filepath.Join(runtime, "src", "native")
	files := map[string][]byte{}
	needed := []string{implementsTraits}
	err := filepath.WalkDir(top, func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || filepath.Ext(path) != ".rs" {
			return err
		}
		rust, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		if filepath.Dir(path) == natives && filepath.Base(path) != "mod.rs" {
			files[strings.TrimSuffix(filepath.Base(path), ".rs")] = rust
			return nil
		}
		needed = append(needed, nativesNamed(rust)...)
		return nil
	})
	if err != nil {
		return err
	}
	keep := map[string]bool{}
	for len(needed) > 0 {
		name := needed[len(needed)-1]
		needed = needed[:len(needed)-1]
		if rust, ok := files[name]; ok && !keep[name] {
			keep[name] = true
			needed = append(needed, nativesNamed(rust)...)
		}
	}
	for name := range files {
		if !keep[name] {
			if err := os.Remove(filepath.Join(natives, name+".rs")); err != nil {
				return err
			}
		}
	}
	list := filepath.Join(natives, "mod.rs")
	declared, err := os.ReadFile(list)
	if err != nil {
		return err
	}
	declared = declaresNative.ReplaceAllFunc(declared, func(declaration []byte) []byte {
		if keep[string(declaresNative.FindSubmatch(declaration)[1])] {
			return declaration
		}
		return nil
	})
	if err := os.WriteFile(list, declared, 0o644); err != nil {
		return err
	}
	return stampRuntime(runtime)
}

func stampRuntime(runtime string) error {
	contents := sha256.New()
	err := filepath.WalkDir(runtime, func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		content, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		name, err := filepath.Rel(runtime, path)
		fmt.Fprintf(contents, "%s %d\n%s", filepath.ToSlash(name), len(content), content)
		return err
	})
	if err != nil {
		return err
	}
	manifest := filepath.Join(runtime, "Cargo.toml")
	content, err := os.ReadFile(manifest)
	if err != nil {
		return err
	}
	stamped := bytes.Replace(content, []byte("version = \"0.1.0\"\n"), fmt.Appendf(nil, "version = \"0.1.0+%x\"\n", contents.Sum(nil)[:6]), 1)
	return os.WriteFile(manifest, stamped, 0o644)
}
