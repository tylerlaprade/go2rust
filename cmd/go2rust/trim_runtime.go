package main

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
)

var (
	namedNatives   = regexp.MustCompile(`\b(?:native|super)::(?:\{([^}]*)\}|(\w+))`)
	declaresNative = regexp.MustCompile(`(?m)^(?:#\[cfg\([^\n]*\)\]\n)?(?:pub )?mod (\w+);\n`)
)

var usesTheRest = []string{
	"crypto_fips140", "crypto_internal_fips140", "internal_godebug", "internal_poll", "internal_poll_unix", "internal_poll_windows",
	"internal_runtime_maps", "internal_synctest", "methods", "runtime_metrics", "syscall",
}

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
	needed := slices.Clone(usesTheRest)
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
	return os.WriteFile(list, declared, 0o644)
}
