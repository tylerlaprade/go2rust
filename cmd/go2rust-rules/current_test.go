package main

import (
	"bytes"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"testing"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

var forLinux = []string{"linux/amd64"}

func reuseProgram(t *testing.T, program string) string {
	t.Helper()
	src, err := filepath.Abs(filepath.Join("testdata", "reuse", program))
	if err != nil {
		t.Fatal(err)
	}
	return src
}

func translateForLinux(t *testing.T, cache, program string) {
	t.Helper()
	if err := run(reuseProgram(t, program), filepath.Join(t.TempDir(), "out"), "", cache, forLinux); err != nil {
		t.Fatal(err)
	}
}

func reusedForLinux(t *testing.T, cache, program string) map[string]bool {
	t.Helper()
	_, _, keys, err := loadForTargets(reuseProgram(t, program), "", cache, forLinux)
	if err != nil {
		t.Fatal(err)
	}
	return currentCrates(keys)
}

func sameFiles(t *testing.T, want, got, when string) {
	t.Helper()
	files := 0
	err := filepath.WalkDir(want, func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		files++
		rel, err := filepath.Rel(want, path)
		if err != nil {
			return err
		}
		held, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		if other, err := os.ReadFile(filepath.Join(got, rel)); err != nil || !bytes.Equal(other, held) {
			t.Errorf("%s: %s is not what a translation from nothing writes: %v", when, rel, err)
		}
		return nil
	})
	if err != nil || files == 0 {
		t.Fatalf("%s: comparing %d files: %v", when, files, err)
	}
}

func utf8Crate(t *testing.T, cache string) (dir, rust string) {
	t.Helper()
	found, err := filepath.Glob(filepath.Join(cache, "*", "go_unicode_utf8", "*_go.rs"))
	if err != nil || len(found) == 0 {
		t.Fatalf("no Rust for unicode/utf8 in the cache: %v", err)
	}
	return filepath.Dir(found[0]), found[0]
}

func withoutRustfmt(t *testing.T) string {
	t.Helper()
	goTool, err := exec.LookPath("go")
	if err != nil {
		t.Fatal(err)
	}
	return filepath.Dir(goTool) + string(os.PathListSeparator) + "/usr/bin" + string(os.PathListSeparator) + "/bin"
}

func TestASharedCacheHoldsWhatEachProgramAloneWrites(t *testing.T) {
	cache := func(programs ...string) string {
		dir := filepath.Join(t.TempDir(), "cache")
		for _, program := range programs {
			translateForLinux(t, dir, program)
		}
		return dir
	}
	shared := map[string]string{"one then two": cache("one", "two"), "two then one": cache("two", "one"), "one, two, one": cache("one", "two", "one")}
	for _, alone := range []string{cache("one"), cache("two")} {
		for order, dir := range shared {
			sameFiles(t, alone, dir, order)
		}
	}
}

func TestACrateIsReusedOnlyWhileItIsWhatWasWritten(t *testing.T) {
	cache := filepath.Join(t.TempDir(), "cache")
	translateForLinux(t, cache, "one")
	dir, rust := utf8Crate(t, cache)
	record := filepath.Join(dir, sourcesIndex)
	recordWritten, err := os.ReadFile(record)
	if err != nil {
		t.Fatal(err)
	}
	rustWritten, err := os.ReadFile(rust)
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.HasPrefix(recordWritten, []byte(keyLine)) {
		t.Fatalf("the crate's record has no key:\n%s", recordWritten)
	}
	if !reusedForLinux(t, cache, "two")[dir] {
		t.Fatal("a crate as it was written is not reused for another program")
	}
	for what, spoil := range map[string]func() error{
		"lost a file":             func() error { return os.Remove(rust) },
		"had a file edited":       func() error { return os.WriteFile(rust, append(bytes.Clone(rustWritten), '\n'), 0o644) },
		"lost a line table":       func() error { return os.Remove(tablePath(rust)) },
		"had its manifest edited": func() error { return os.WriteFile(filepath.Join(dir, "Cargo.toml"), nil, 0o644) },
		"has another key": func() error {
			_, entries, _ := bytes.Cut(recordWritten, []byte("\n"))
			return os.WriteFile(record, append([]byte(keyLine+"another\n"), entries...), 0o644)
		},
		"has its key below another": func() error {
			return os.WriteFile(record, append([]byte(keyLine+"another\n"), recordWritten...), 0o644)
		},
		"has no key": func() error {
			_, entries, _ := bytes.Cut(recordWritten, []byte("\n"))
			return os.WriteFile(record, entries, 0o644)
		},
		"has no record": func() error { return os.Remove(record) },
	} {
		if err := spoil(); err != nil {
			t.Fatal(err)
		}
		if reusedForLinux(t, cache, "two")[dir] {
			t.Errorf("a crate that %s is reused", what)
		}
		translateForLinux(t, cache, "two")
		if got, err := os.ReadFile(rust); err != nil || !bytes.Equal(got, rustWritten) {
			t.Errorf("a crate that %s does not hold its Rust again: %v", what, err)
		}
		if got, err := os.ReadFile(record); err != nil || !bytes.Equal(got, recordWritten) {
			t.Errorf("a crate that %s does not have its record again: %v", what, err)
		}
		if !reusedForLinux(t, cache, "two")[dir] {
			t.Errorf("a crate that %s is not reused once it is made again", what)
		}
	}
}

func TestACrateFormattedBadlyOrNotAtAllIsMadeAgain(t *testing.T) {
	usual := os.Getenv("PATH")
	failing := t.TempDir()
	if err := os.WriteFile(filepath.Join(failing, "rustfmt"), []byte("#!/bin/sh\nif [ \"$1\" = --version ]; then echo rustfmt; exit 0; fi\nexit 1\n"), 0o755); err != nil {
		t.Fatal(err)
	}
	fresh := filepath.Join(t.TempDir(), "cache")
	translateForLinux(t, fresh, "one")
	for when, path := range map[string]string{
		"after rustfmt failed":      failing + string(os.PathListSeparator) + usual,
		"after rustfmt was missing": withoutRustfmt(t),
	} {
		cache := filepath.Join(t.TempDir(), "cache")
		t.Setenv("PATH", path)
		translateForLinux(t, cache, "one")
		if dir, _ := utf8Crate(t, cache); when == "after rustfmt failed" {
			if key, _ := readSourcesIndex(dir); key != "" {
				t.Errorf("a crate rustfmt failed on has the key %s", key)
			}
		}
		t.Setenv("PATH", usual)
		translateForLinux(t, cache, "one")
		sameFiles(t, fresh, cache, when)
	}
}

func TestARecordDoesNotVouchForAnotherTranslationsFiles(t *testing.T) {
	usual := os.Getenv("PATH")
	cache := filepath.Join(t.TempDir(), "cache")
	translateForLinux(t, cache, "one")
	dir, rust := utf8Crate(t, cache)
	record := filepath.Join(dir, sourcesIndex)
	formattedRecord, err := os.ReadFile(record)
	if err != nil {
		t.Fatal(err)
	}
	formatted, err := os.ReadFile(rust)
	if err != nil {
		t.Fatal(err)
	}
	t.Setenv("PATH", withoutRustfmt(t))
	translateForLinux(t, cache, "one")
	t.Setenv("PATH", usual)
	if unformatted, err := os.ReadFile(rust); err != nil || bytes.Equal(unformatted, formatted) {
		t.Fatalf("a translation without rustfmt wrote the same Rust, so this test shows nothing: %v", err)
	}
	if err := os.WriteFile(record, formattedRecord, 0o644); err != nil {
		t.Fatal(err)
	}
	if reusedForLinux(t, cache, "one")[dir] {
		t.Fatal("one translation's record beside another's files is taken for a current crate")
	}
	translateForLinux(t, cache, "one")
	if got, err := os.ReadFile(rust); err != nil || !bytes.Equal(got, formatted) {
		t.Errorf("the crate was not made again: %v", err)
	}
}

func TestALineTableIsMadeAgainWhenItsGoFileMoves(t *testing.T) {
	dir := t.TempDir()
	table := func(goFile string) []byte {
		t.Helper()
		files := map[string]string{"lib.rs": "pub fn f() {}\n"}
		lines := map[string]*fileLines{"lib.rs": {goFile: goFile}}
		if err := writeRust(dir, "lib.rs", files, lines, "[package]\n", formatterProgram{version: "none"}, ""); err != nil {
			t.Fatal(err)
		}
		written, err := os.ReadFile(filepath.Join(dir, "lib.lines"))
		if err != nil {
			t.Fatal(err)
		}
		return written
	}
	before, after := table("/go/src/p/p.go"), table("/moved/src/p/p.go")
	if !bytes.Contains(before, []byte("/go/src/p/p.go")) || !bytes.Contains(after, []byte("/moved/src/p/p.go")) {
		t.Errorf("the table names %q, then %q, for a Go file that moved", before, after)
	}
}

func TestACrateIsKeyedForTheTargetsThatTranslateIt(t *testing.T) {
	for _, program := range []string{"one", "two"} {
		translators, _, keys, err := loadForTargets(reuseProgram(t, program), "", filepath.Join(t.TempDir(), "cache"), everyTarget)
		if err != nil {
			t.Fatal(err)
		}
		out := filepath.Join(t.TempDir(), "out")
		for _, tr := range translators {
			if err := tr.program(out); err != nil {
				t.Fatal(err)
			}
		}
		written := 0
		for _, tr := range translators {
			for path := range tr.keys {
				dir := filepath.Join(tr.cache, rules.CrateName(path))
				if keys[dir] == "" {
					continue
				}
				for _, other := range translators {
					if _, translated := other.crates[dir]; !translated {
						continue
					}
					written++
					if _, translated := tr.crates[dir]; !translated {
						t.Errorf("%s: the key of %s covers %s, which does not translate it, though %s does", program, path, tr.target, other.target)
					}
					break
				}
			}
		}
		if written == 0 {
			t.Fatalf("%s: no keyed crate was translated", program)
		}
	}
}

func TestACrateKeyFollowsEveryInput(t *testing.T) {
	translators := func() []*translator {
		return []*translator{
			{target: "linux/amd64", rt: "/rt", cache: "/cache", adapters: map[string]string{"a": "/rt/adapters/a.rs"}, keys: map[string]string{"p": "linux"}, reused: map[string]bool{"p": true}},
			{target: "darwin/arm64", rt: "/rt", cache: "/cache", adapters: map[string]string{"a": "/rt/adapters/a.rs"}, keys: map[string]string{"p": "darwin"}, reused: map[string]bool{"p": true}},
		}
	}
	base := crateKeys(translators(), "translator", "formatter")["/cache/go_p"]
	if base == "" {
		t.Fatal("a package every target reuses has no key")
	}
	for input, change := range map[string]func(ts []*translator) string{
		"the translator": func(ts []*translator) string { return crateKeys(ts, "another translator", "formatter")["/cache/go_p"] },
		"the formatter":  func(ts []*translator) string { return crateKeys(ts, "translator", "another formatter")["/cache/go_p"] },
		"the runtime's folder": func(ts []*translator) string {
			ts[0].rt = "/elsewhere"
			return crateKeys(ts, "translator", "formatter")["/cache/go_p"]
		},
		"where the cache is from the runtime": func(ts []*translator) string {
			ts[0].cache = "/deeper/cache"
			return crateKeys(ts, "translator", "formatter")["/deeper/cache/go_p"]
		},
		"the runtime's adapters": func(ts []*translator) string {
			ts[0].adapters["b"] = "/rt/adapters/b.rs"
			return crateKeys(ts, "translator", "formatter")["/cache/go_p"]
		},
		"the package on one target": func(ts []*translator) string {
			ts[1].keys["p"] = "changed"
			return crateKeys(ts, "translator", "formatter")["/cache/go_p"]
		},
		"the targets that have the package": func(ts []*translator) string {
			delete(ts[1].keys, "p")
			delete(ts[1].reused, "p")
			return crateKeys(ts, "translator", "formatter")["/cache/go_p"]
		},
	} {
		if key := change(translators()); key == "" || key == base {
			t.Errorf("changing %s left the crate's key at %q", input, key)
		}
	}
	once := translators()
	once[1].reused["p"] = false
	if key, keyed := crateKeys(once, "translator", "formatter")["/cache/go_p"]; keyed {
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
