package main

import (
	"bytes"
	"io/fs"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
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
	translators, _, err := planForTargets(reuseProgram(t, program), "", cache, forLinux)
	if err != nil {
		t.Fatal(err)
	}
	return currentCrates(translators)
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
	return filepath.Dir(goTool)
}

func TestRelativeCacheIsResolvedFromTheCaller(t *testing.T) {
	src := reuseProgram(t, "one")
	rt, err := filepath.Abs("../../rt")
	if err != nil {
		t.Fatal(err)
	}
	t.Chdir(t.TempDir())
	if err := run(src, "out", rt, "cache", forLinux); err != nil {
		t.Fatal(err)
	}
	dir, _ := utf8Crate(t, "cache")
	manifest, err := os.ReadFile(filepath.Join("out", "Cargo.toml"))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(manifest), `path = "../`+filepath.ToSlash(dir)+`"`) {
		t.Fatalf("wrong cache path in %s", manifest)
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

func TestTheCrateOfAnUnnamedTypeIsMadeAgainWhenItIsNotAsWritten(t *testing.T) {
	cache := filepath.Join(t.TempDir(), "cache")
	translateForLinux(t, cache, "unnamed")
	written, err := filepath.Glob(filepath.Join(cache, "*", "go_shape_*", "*.*"))
	if err != nil || len(written) == 0 {
		t.Fatalf("the program's crates have no unnamed type's among them: %v", err)
	}
	for _, file := range written {
		want, err := os.ReadFile(file)
		if err != nil {
			t.Fatal(err)
		}
		for what, spoil := range map[string]func() error{
			"lost":   func() error { return os.Remove(file) },
			"edited": func() error { return os.WriteFile(file, append(bytes.Clone(want), '\n'), 0o644) },
		} {
			if err := spoil(); err != nil {
				t.Fatal(err)
			}
			translateForLinux(t, cache, "unnamed")
			if got, err := os.ReadFile(file); err != nil || !bytes.Equal(got, want) {
				t.Errorf("%s, %s, is not as it was written again: %v", file, what, err)
			}
		}
	}
}

func TestACrateFormattedBadlyOrNotAtAllIsMadeAgain(t *testing.T) {
	usual := os.Getenv("PATH")
	failing := rustfmtForTest(t, "")
	fresh := filepath.Join(t.TempDir(), "cache")
	translateForLinux(t, fresh, "one")
	for when, path := range map[string]string{
		"after rustfmt failed":      failing,
		"after rustfmt was missing": withoutRustfmt(t),
	} {
		cache := filepath.Join(t.TempDir(), "cache")
		t.Setenv("PATH", path)
		translateForLinux(t, cache, "one")
		if dir, _ := utf8Crate(t, cache); when == "after rustfmt failed" {
			if keys, _ := readSourcesIndex(dir); len(keys) > 0 {
				t.Errorf("a crate rustfmt failed on has the keys %v", keys)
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
		if err := writeRust(dir, "go_p", "lib.rs", files, nil, lines, "[package]\n", nil, formatterProgram{version: "none"}, nil, true); err != nil {
			t.Fatal(err)
		}
		written, err := os.ReadFile(filepath.Join(dir, "lib.lines"))
		if err != nil {
			t.Fatal(err)
		}
		return written
	}
	before, after := table("/go/src/p/p.go"), table("/moved/src/p/p.go")
	if len(before)%8 != 0 || len(after)%8 != 0 {
		t.Fatal("linked source tables must start on pointer boundaries")
	}
	if !bytes.Contains(before, []byte("/go/src/p/p.go")) || !bytes.Contains(after, []byte("/moved/src/p/p.go")) {
		t.Errorf("the table names %q, then %q, for a Go file that moved", before, after)
	}
}

func TestALineTableIsMadeAgainWhenOnlyTheTableChanges(t *testing.T) {
	dir := t.TempDir()
	files := map[string]string{"lib.rs": "pub fn f() {}\n"}
	var tables [][]byte
	for _, takesArguments := range []bool{false, true} {
		lines := map[string]*fileLines{"lib.rs": {goFile: "/go/src/p/p.go", funcs: []string{"p.f"}, rust: []string{"f"}, takesArguments: []bool{takesArguments}, files: []string{"/go/src/p/p.go"}}}
		if err := writeRust(dir, "go_p", "lib.rs", files, nil, lines, "[package]\n", nil, formatterProgram{version: "none"}, nil, true); err != nil {
			t.Fatal(err)
		}
		table, err := os.ReadFile(filepath.Join(dir, "lib.lines"))
		if err != nil {
			t.Fatal(err)
		}
		tables = append(tables, table)
	}
	if bytes.Equal(tables[0], tables[1]) {
		t.Error("the table of a function that now takes arguments was left as it was")
	}
}

func TestTheTranslationPlanIsWhatIsTranslated(t *testing.T) {
	for _, program := range []string{"one", "two"} {
		translators, _, err := planForTargets(reuseProgram(t, program), "", filepath.Join(t.TempDir(), "cache"), everyTarget)
		if err != nil {
			t.Fatal(err)
		}
		out := filepath.Join(t.TempDir(), "out")
		for _, tr := range translators {
			if err := tr.program(out); err != nil {
				t.Fatal(err)
			}
			if len(tr.planned) == 0 {
				t.Fatalf("%s for %s: nothing is planned", program, tr.target)
			}
			for path := range tr.planned {
				if _, translated := tr.done[path]; !translated {
					t.Errorf("%s for %s: %s is planned and not translated", program, tr.target, path)
				}
			}
			for path := range tr.done {
				if _, planned := tr.planned[path]; !planned && !rules.NativePackage(path) {
					t.Errorf("%s for %s: %s is translated and not planned", program, tr.target, path)
				}
			}
			if !maps.Equal(tr.planned, tr.read) {
				for path, key := range tr.read {
					if tr.planned[path] != key {
						t.Errorf("%s for %s: the key listed for %s is not the key of what was loaded", program, tr.target, path)
					}
				}
				t.Errorf("%s for %s: %d crates are planned from the listing and %d from what was loaded", program, tr.target, len(tr.planned), len(tr.read))
			}
		}
	}
}

func TestOnlyTheTargetBeingTranslatedIsLoaded(t *testing.T) {
	translators, _, err := planForTargets(reuseProgram(t, "two"), "", filepath.Join(t.TempDir(), "cache"), everyTarget)
	if err != nil {
		t.Fatal(err)
	}
	loaded := func() int {
		n := 0
		for _, tr := range translators {
			n += len(tr.roots) + len(tr.shared)
		}
		return n
	}
	if n := loaded(); n > 0 {
		t.Fatalf("planning loaded %d packages", n)
	}
	out := filepath.Join(t.TempDir(), "out")
	for _, tr := range translators {
		if err := tr.program(out); err != nil {
			t.Fatal(err)
		}
		if n := loaded(); n > 0 {
			t.Fatalf("%d packages are still loaded after %s was translated", n, tr.target)
		}
	}
}

func TestACrateFoundCurrentIsNotSkippedWhenItsSourcesAreNotTheListedOnes(t *testing.T) {
	cache := filepath.Join(t.TempDir(), "cache")
	translateForLinux(t, cache, "one")
	translators, _, err := planForTargets(reuseProgram(t, "one"), "", cache, forLinux)
	if err != nil {
		t.Fatal(err)
	}
	tr := translators[0]
	tr.current = currentCrates(translators)
	dir, _ := utf8Crate(t, cache)
	if !tr.current[dir] {
		t.Fatal("the crate is not found current, so this test shows nothing")
	}
	tr.planned["unicode/utf8"] += "x"
	err = tr.program(filepath.Join(t.TempDir(), "out"))
	if err == nil || !strings.Contains(err.Error(), "unicode/utf8") {
		t.Fatalf("a crate whose loaded sources differ from the listed ones was skipped: %v", err)
	}
}

func TestACrateIsReusedOnlyForTheTargetsItWasWrittenFrom(t *testing.T) {
	cache := t.TempDir()
	dir := filepath.Join(cache, rules.CrateName("p"))
	if err := os.MkdirAll(dir, 0o755); err != nil {
		t.Fatal(err)
	}
	planning := func(target, key string) *translator {
		return &translator{target: target, cache: cache, planned: map[string]string{"p": key}}
	}
	write := func(targets, keys []string) {
		t.Helper()
		files := map[string]string{"lib.rs": "pub fn f() {}\n"}
		lines := map[string]*fileLines{"lib.rs": {goFile: "/go/src/p/p.go"}}
		if err := writeRust(dir, "go_p", "lib.rs", files, nil, lines, "[package]\n", nil, formatterProgram{version: "none"}, keyEntries(targets, keys), true); err != nil {
			t.Fatal(err)
		}
	}
	amd, arm := planning("linux/amd64", "a"), planning("linux/arm64", "b")
	for _, c := range []struct {
		written    string
		targets    []string
		keys       []string
		translator []*translator
		current    bool
	}{
		{"from both targets", []string{"linux/amd64", "linux/arm64"}, []string{"a", "b"}, []*translator{amd, arm}, true},
		{"from both targets in the other order", []string{"linux/arm64", "linux/amd64"}, []string{"b", "a"}, []*translator{amd, arm}, false},
		{"from one target of the two that translate it", []string{"linux/amd64"}, []string{"a"}, []*translator{amd, arm}, false},
		{"from two targets when one translates it", []string{"linux/amd64", "linux/arm64"}, []string{"a", "b"}, []*translator{amd}, false},
		{"from one target", []string{"linux/amd64"}, []string{"a"}, []*translator{amd}, true},
		{"from one target with other sources", []string{"linux/amd64"}, []string{"a"}, []*translator{planning("linux/amd64", "c")}, false},
		{"for another target with the same key", []string{"linux/amd64"}, []string{"a"}, []*translator{planning("linux/arm64", "a")}, false},
		{"with one target's version not reusable", []string{"linux/amd64", "linux/arm64"}, []string{"a", ""}, []*translator{amd, arm}, false},
		{"from one target when another translates it without a key", []string{"linux/amd64"}, []string{"a"}, []*translator{amd, planning("linux/arm64", "")}, false},
	} {
		write(c.targets, c.keys)
		if got := currentCrates(c.translator)[dir]; got != c.current {
			t.Errorf("a crate written %s: current is %v, want %v", c.written, got, c.current)
		}
	}
}

func TestACrateKeyFollowsEveryInput(t *testing.T) {
	translating := func() *translator {
		return &translator{target: "linux/amd64", rt: "/rt", cache: "/cache", adapters: map[string]runtimeAdapter{"a": {file: "/rt/adapters/a.rs"}}, settings: translationSettings("translator", formatterProgram{version: "formatter"})}
	}
	base := translating().crateKey("p", "read")
	for input, change := range map[string]func(tr *translator) string{
		"the translator": func(tr *translator) string {
			tr.settings = translationSettings("another translator", formatterProgram{version: "formatter"})
			return tr.crateKey("p", "read")
		},
		"the formatter": func(tr *translator) string {
			tr.settings = translationSettings("translator", formatterProgram{version: "another formatter"})
			return tr.crateKey("p", "read")
		},
		"the runtime's folder": func(tr *translator) string {
			tr.rt = "/elsewhere"
			return tr.crateKey("p", "read")
		},
		"where the cache is from the runtime": func(tr *translator) string {
			tr.cache = "/deeper/cache"
			return tr.crateKey("p", "read")
		},
		"the runtime's adapters": func(tr *translator) string {
			tr.adapters["b"] = runtimeAdapter{file: "/rt/adapters/b.rs"}
			return tr.crateKey("p", "read")
		},
		"what the translation reads": func(tr *translator) string { return tr.crateKey("p", "read otherwise") },
	} {
		if key := change(translating()); key == base {
			t.Errorf("changing %s left the crate's key at %q", input, key)
		}
	}
}

func TestAPackageKeyFollowsItsFilesImportsAndPushedFunctions(t *testing.T) {
	src, err := filepath.Abs(filepath.Join("testdata", "reuse", "two"))
	if err != nil {
		t.Fatal(err)
	}
	planning := &translator{target: "linux/amd64", cache: t.TempDir()}
	pkgs, err := load(packages.LoadAllSyntax|packages.NeedModule, src, "linux/amd64", parseBuildFlags(""), nil, &planning.parsed)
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
	base := packageKeys(pkgs, "linux/amd64", nil, nil, planning.parsedSource)
	planned := planning.crateKeys(pkgs, nil, planning.parsedSource)
	if planned["math/bits"] == "" || planned["unicode/utf8"] == "" {
		t.Fatalf("the plan has no key for a standard library package: %v", planned)
	}
	if key, listed := planned["two"]; !listed || key != "" {
		t.Fatalf("the plan for the program's own package is %q, %v, want it planned without a key", key, listed)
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
	original, _ := planning.parsed.Load(file)
	planning.parsed.Store(file, append(bytes.Clone(original.([]byte)), '\n'))
	edited := packageKeys(pkgs, "linux/amd64", nil, nil, planning.parsedSource)
	planning.parsed.Store(file, original)
	second := &translator{target: "linux/amd64", cache: planning.cache}
	planning.parsed.Range(func(name, text any) bool {
		second.parsed.Store(name, text)
		return true
	})
	second.parsed.Store(file, append(bytes.Clone(original.([]byte)), '\n'))
	if own := packageKeys(pkgs, "linux/amd64", nil, nil, planning.parsedSource); own["math/bits"] != base["math/bits"] {
		t.Error("the text another target parsed changed this target's key")
	}
	if theirs := packageKeys(pkgs, "linux/amd64", nil, nil, second.parsedSource); theirs["math/bits"] == base["math/bits"] {
		t.Error("a target's key does not follow the text it parsed")
	}
	differ("a changed file of math/bits", edited, "math/bits", "two")
	pushed := packageKeys(pkgs, "linux/amd64", map[string]string{"math/bits.absent": "runtime.absent"}, nil, planning.parsedSource)
	differ("a function another package implements for math/bits", pushed, "math/bits", "two")
	other := packageKeys(pkgs, "darwin/arm64", nil, nil, planning.parsedSource)
	differ("another target", other, "math/bits", "unicode/utf8", "two")
	pkgs[0].Module.GoVersion = "1.21"
	differ("another go line in go.mod", packageKeys(pkgs, "linux/amd64", nil, nil, planning.parsedSource), "two")
}

func TestAdapterDependenciesFollowItsRust(t *testing.T) {
	tr := &translator{cache: t.TempDir(), adapters: map[string]runtimeAdapter{}}
	file := filepath.Join(tr.cache, "adapter.rs")
	tr.adapters["a"] = runtimeAdapter{file: file, text: "use go_b as b;"}
	first := tr.crateKey("a", "read")
	tr.adapters["a"] = runtimeAdapter{file: file, text: "use go_c as c;"}
	if first == tr.crateKey("a", "read") {
		t.Fatal("the adapter changed imports but the manifest stayed current")
	}
}
