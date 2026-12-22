package main

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"testing"

	"golang.org/x/tools/go/packages"
)

func translateForLinux(t *testing.T, cache, program string) {
	t.Helper()
	src, err := filepath.Abs(filepath.Join("testdata", "reuse", program))
	if err != nil {
		t.Fatal(err)
	}
	if err := run(src, filepath.Join(t.TempDir(), "out"), "", cache, []string{"linux/amd64"}); err != nil {
		t.Fatal(err)
	}
}

func TestASharedCacheHoldsWhatEachProgramAloneWrites(t *testing.T) {
	cache := func(programs ...string) string {
		dir := filepath.Join(t.TempDir(), "cache")
		for _, program := range programs {
			translateForLinux(t, dir, program)
		}
		return dir
	}
	shared := []string{cache("one", "two"), cache("two", "one"), cache("one", "two", "one")}
	for _, alone := range []string{cache("one"), cache("two")} {
		files := 0
		err := filepath.WalkDir(alone, func(path string, d fs.DirEntry, err error) error {
			if err != nil || d.IsDir() || d.Name() == crateKeyFile {
				return err
			}
			files++
			want, err := os.ReadFile(path)
			if err != nil {
				return err
			}
			rel, err := filepath.Rel(alone, path)
			if err != nil {
				return err
			}
			for _, dir := range shared {
				got, err := os.ReadFile(filepath.Join(dir, rel))
				if err != nil {
					t.Errorf("a shared cache lacks %s: %v", rel, err)
				} else if !bytes.Equal(got, want) {
					t.Errorf("%s in a shared cache is not what its program alone writes", rel)
				}
			}
			return nil
		})
		if err != nil {
			t.Fatal(err)
		}
		if files == 0 {
			t.Fatal("a program alone wrote nothing to its cache")
		}
	}
}

func TestACrateWithACurrentKeyIsLeftAlone(t *testing.T) {
	cache := filepath.Join(t.TempDir(), "cache")
	translateForLinux(t, cache, "one")
	rust, err := filepath.Glob(filepath.Join(cache, "*", "go_unicode_utf8", "*_go.rs"))
	if err != nil || len(rust) == 0 {
		t.Fatalf("no Rust for unicode/utf8 in the cache: %v", err)
	}
	key := filepath.Join(filepath.Dir(rust[0]), crateKeyFile)
	written, err := os.ReadFile(key)
	if err != nil {
		t.Fatalf("the crate has no key: %v", err)
	}
	if err := os.Remove(rust[0]); err != nil {
		t.Fatal(err)
	}
	translateForLinux(t, cache, "two")
	if _, err := os.Stat(rust[0]); err == nil {
		t.Fatal("a crate whose key was current was written again")
	}
	if err := os.WriteFile(key, append(written, 'x'), 0o644); err != nil {
		t.Fatal(err)
	}
	translateForLinux(t, cache, "two")
	if _, err := os.Stat(rust[0]); err != nil {
		t.Fatalf("a crate with another key was not written again: %v", err)
	}
	if again, err := os.ReadFile(key); err != nil || !bytes.Equal(again, written) {
		t.Fatalf("the crate's key after it was written again is %q, want %q: %v", again, written, err)
	}
	if err := os.Remove(rust[0]); err != nil {
		t.Fatal(err)
	}
	if err := os.Remove(key); err != nil {
		t.Fatal(err)
	}
	translateForLinux(t, cache, "one")
	if _, err := os.Stat(rust[0]); err != nil {
		t.Fatalf("a crate without a key was not written again: %v", err)
	}
}

func TestACrateKeyFollowsEveryInput(t *testing.T) {
	translators := func() []*translator {
		return []*translator{
			{target: "linux/amd64", rt: "/rt", cache: "/cache", adapters: map[string]string{"a": "/rt/adapters/a.rs"}, keys: map[string]string{"p": "linux"}, reused: map[string]bool{"p": true}},
			{target: "darwin/arm64", rt: "/rt", cache: "/cache", adapters: map[string]string{"a": "/rt/adapters/a.rs"}, keys: map[string]string{"p": "darwin"}, reused: map[string]bool{"p": true}},
		}
	}
	base := crateKeys(translators(), "translator")["/cache/go_p"]
	if base == "" {
		t.Fatal("a package every target reuses has no key")
	}
	for input, change := range map[string]func(ts []*translator) string{
		"the translator": func(ts []*translator) string { return crateKeys(ts, "another translator")["/cache/go_p"] },
		"the runtime's folder": func(ts []*translator) string {
			ts[0].rt = "/elsewhere"
			return crateKeys(ts, "translator")["/cache/go_p"]
		},
		"where the cache is from the runtime": func(ts []*translator) string {
			ts[0].cache = "/deeper/cache"
			return crateKeys(ts, "translator")["/deeper/cache/go_p"]
		},
		"the runtime's adapters": func(ts []*translator) string {
			ts[0].adapters["b"] = "/rt/adapters/b.rs"
			return crateKeys(ts, "translator")["/cache/go_p"]
		},
		"the package on one target": func(ts []*translator) string {
			ts[1].keys["p"] = "changed"
			return crateKeys(ts, "translator")["/cache/go_p"]
		},
		"the targets that have the package": func(ts []*translator) string {
			delete(ts[1].keys, "p")
			delete(ts[1].reused, "p")
			return crateKeys(ts, "translator")["/cache/go_p"]
		},
	} {
		if key := change(translators()); key == "" || key == base {
			t.Errorf("changing %s left the crate's key at %q", input, key)
		}
	}
	once := translators()
	once[1].reused["p"] = false
	if key, keyed := crateKeys(once, "translator")["/cache/go_p"]; keyed {
		t.Errorf("a package one target cannot reuse has the key %q", key)
	}
}

func TestAPackageKeyFollowsItsFilesImportsAndPushedFunctions(t *testing.T) {
	src, err := filepath.Abs(filepath.Join("testdata", "reuse", "two"))
	if err != nil {
		t.Fatal(err)
	}
	pkgs, err := load(packages.LoadAllSyntax|packages.NeedModule, src, "linux/amd64", nil)
	if err != nil || packages.PrintErrors(pkgs) > 0 {
		t.Fatalf("loading %s: %v", src, err)
	}
	var bits *packages.Package
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		if p.PkgPath == "math/bits" {
			bits = p
		}
	})
	if bits == nil {
		t.Fatal("the program does not import math/bits")
	}
	base, reused := packageKeys(pkgs, "linux/amd64", nil)
	if !reused["math/bits"] || !reused["unicode/utf8"] || reused["two"] {
		t.Fatalf("reusable packages are %v, want the standard library's and not the program's", reused)
	}
	differ := func(what string, keys map[string]string, changed ...string) {
		t.Helper()
		for path, key := range base {
			wantChange := false
			for _, c := range changed {
				wantChange = wantChange || c == path
			}
			if (keys[path] != key) != wantChange && (path == "math/bits" || path == "unicode/utf8" || path == "two") {
				t.Errorf("%s: the key of %s changed: %v, want %v", what, path, keys[path] != key, wantChange)
			}
		}
	}
	file := bits.CompiledGoFiles[0]
	original, _ := parsedSources.Load(file)
	parsedSources.Store(file, append(bytes.Clone(original.([]byte)), '\n'))
	edited, _ := packageKeys(pkgs, "linux/amd64", nil)
	parsedSources.Store(file, original)
	differ("a changed file of math/bits", edited, "math/bits", "two")
	pushed, _ := packageKeys(pkgs, "linux/amd64", map[string]string{"two.absent": "math/bits.absent"})
	differ("a function math/bits implements for the program", pushed, "two")
	native, _ := packageKeys(pkgs, "linux/amd64", map[string]string{"math/bits.absent": "runtime.absent", "unicode/utf8.absent": "math/bits.absent"})
	differ("functions the rules call the runtime for", native)
	other, _ := packageKeys(pkgs, "darwin/arm64", nil)
	differ("another target", other, "math/bits", "unicode/utf8", "two")
}
