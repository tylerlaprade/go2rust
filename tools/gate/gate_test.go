package main

import (
	"errors"
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"
)

const (
	sevenInGo = `package main

import "fmt"

func main() {
	total := 7
	fmt.Println(total)
}
`
	seven = `fn main() {
    let total = 7;
    println!("{total}");
}
`
	helloInGo = `package main

import "fmt"

func main() {
	fmt.Println("hello world")
}
`
	hello = `fn main() {
    println!("hello world");
}
`
	manifest = `[package]
name = "sample"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "sample"
path = "main.rs"

[workspace]
`
	library = `[package]
name = "gort"
version = "0.1.0"
edition = "2021"

[lib]
path = "lib.rs"
`
	needsLibrary = "\n[dependencies]\ngort = { path = \"../cache/gort\" }\n"
	shortMacro   = "#[macro_export]\nmacro_rules! show {\n    ($x:expr) => { println!(\"{}\", $x) };\n}\n"
	longMacro    = "#[macro_export]\nmacro_rules! show {\n    ($x:expr) => {{\n        let mut state = 0;\n        while state < $x { state += 1; }\n        println!(\"{}\", state)\n    }};\n}\n"
)

func testGate(t *testing.T) *gate {
	t.Helper()
	g, err := newGate(".", t.TempDir(), 2)
	if err != nil {
		t.Fatal(err)
	}
	return g
}

func (g *gate) measured(t *testing.T, golang string, files map[string]string) size {
	t.Helper()
	base := t.TempDir()
	side := &translator{outputs: base, besideTheGo: true, cache: filepath.Join(base, "cache"), runtime: filepath.Join(base, "cache", "gort"), target: filepath.Join(base, "target")}
	p := program{name: "sample", module: filepath.Join(base, "go"), inModule: "."}
	write(t, base, map[string]string{"go/main.go": golang})
	write(t, base, files)
	c, err := g.compile(side, p, "check")
	if err != nil {
		t.Fatal(err)
	}
	s, err := g.measure(side, p, c)
	if err != nil {
		t.Fatal(err)
	}
	return s
}

func write(t *testing.T, dir string, files map[string]string) {
	t.Helper()
	for name, text := range files {
		path := filepath.Join(dir, filepath.FromSlash(name))
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
}

func rust(main string, more ...string) map[string]string {
	all := map[string]string{"sample/Cargo.toml": manifest, "sample/main.rs": main}
	for i := 0; i < len(more); i += 2 {
		all[more[i]] = more[i+1]
	}
	return all
}

func TestWhatAProgramMayNotGain(t *testing.T) {
	g := testGate(t)
	withLibrary := func(macro string) map[string]string {
		all := rust("use gort::show;\nfn main() {\n    let total = 7;\n    show!(total);\n}\n", "cache/gort/Cargo.toml", library, "cache/gort/lib.rs", macro)
		all["sample/Cargo.toml"] += needsLibrary
		return all
	}
	moved := withLibrary(longMacro)
	moved["sample/main.rs"] = strings.Replace(moved["sample/main.rs"], "show!(total);", "show!(total)", 1)
	for _, test := range []struct {
		name, golang string
		before, now  map[string]string
		gains        []string
	}{
		{"nothing", sevenInGo, rust(seven), rust(seven), nil},
		{"a trailing comma", sevenInGo, rust(strings.Replace(seven, `"{total}"`, `"{}", total`, 1)), rust(strings.Replace(seven, `"{total}"`, `"{}", total,`, 1)), nil},
		{"a string on 606 lines", sevenInGo, rust(seven), rust(strings.Replace(seven, `"{total}"`, "\"\\\n"+strings.Repeat("        \\\n", 602)+"        {total}\"", 1)), []string{"bytes of literals", "bytes of literals with the library's macros written out", "lines"}},
		{"a string written the long way", helloInGo, rust(hello), rust(strings.Replace(hello, "hello world", `\u{000068}\u{000065}llo world`, 1)), []string{"bytes of literals", "bytes of literals with the library's macros written out"}},
		{"a boolean moved into the printed text", sevenInGo, rust(strings.Replace(seven, `"{total}"`, `"{}", false`, 1)), rust(strings.Replace(seven, `"{total}"`, `"false"`, 1)), nil},
		{"a variable replaced by a boolean", sevenInGo, rust(strings.Replace(seven, `"{total}"`, `"{}", total`, 1)), rust(strings.Replace(seven, `"{total}"`, `"{}", false`, 1)), []string{"bytes of literals", "bytes of literals with the library's macros written out"}},
		{"a table in one string", sevenInGo, rust(strings.Replace(seven, "7", "\"a\".len() + 6", 1)), rust(strings.Replace(seven, "7", "\""+strings.Repeat("a", 60_000)+"\".len() - 59_993", 1)), []string{"bytes of literals", "bytes of literals with the library's macros written out"}},
		{"another name", sevenInGo, rust(seven), rust(strings.ReplaceAll(seven, "total", "_t117")), []string{"names that aren't in its Go"}},
		{"another name inside a macro's call", sevenInGo, rust(strings.Replace(seven, `"{total}"`, `"{}", { let total = 8; total - 1 }`, 1)), rust(strings.Replace(seven, `"{total}"`, `"{}", { let _t1 = 8; _t1 - 1 }`, 1)), []string{"names that aren't in its Go"}},
		{"code in an included file", sevenInGo, rust(seven), rust("fn main() {\n    include!(\"compute.inc\");\n}\n", "sample/compute.inc", "{\n    let mut state = 0;\n    loop {\n        match state {\n            7 => break,\n            _ => state += 1,\n        }\n    }\n    println!(\"{state}\");\n}\n"), []string{"tokens", "tokens with the library's macros written out", "bytes of literals", "bytes of literals with the library's macros written out", "lines", "names that aren't in its Go"}},
		{"a lost comment", "// Keep this!\n" + sevenInGo, rust("// Keep this!\n" + seven), rust(seven), []string{"lost Go comments"}},
		{"one lost copy", "// Again\n// Again\n" + sevenInGo, rust("// Again\n// Again\n" + seven), rust("// Again\n" + seven), []string{"lost Go comments"}},
		{"comment punctuation", "// Careful!\n" + sevenInGo, rust("// Careful!\n" + seven), rust("// Careful\n" + seven), []string{"comments that aren't in its Go", "lost Go comments"}},
		{"comment swap", "// again\n// Try again now\n" + sevenInGo, rust("// again\n// Try again now\n" + seven), rust("// Try again now\n// again\n" + seven), nil},
		{"comment rewrapped", "/* Read this again */\n" + sevenInGo, rust("// Read this again\n\n" + seven), rust("    // Read this\n    // again\n" + seven), nil},
		{"comments", sevenInGo, rust(seven), rust(strings.Replace(seven, "    let", "    // generated control-flow boundary\n    let", 1)), []string{"lines", "comments that aren't in its Go"}},
		{"padding in hello world", helloInGo, rust(hello), rust(hello + "\n#[allow(dead_code)]\nfn unused_padding(value: usize) -> usize {\n    value.wrapping_add(0)\n}\n"), []string{"tokens", "tokens with the library's macros written out", "bytes of literals", "bytes of literals with the library's macros written out", "lines", "names that aren't in its Go"}},
		{"a longer Cargo.toml", helloInGo, rust(hello), map[string]string{"sample/main.rs": hello, "sample/Cargo.toml": manifest + "\n[profile.dev]\ndebug = false\n"}, []string{"lines of Cargo.toml"}},
		{"a library it had not needed", sevenInGo, rust(seven), withLibrary(shortMacro), []string{"tokens", "tokens with the library's macros written out", "lines", "lines of Cargo.toml", "crates, where it needed none"}},
		{"a longer macro in the library", sevenInGo, withLibrary(shortMacro), withLibrary(longMacro), nil},
		{"a C library it had not needed", helloInGo, rust(hello, "sample/build.rs", "fn main() {}\n"), rust(hello, "sample/build.rs", "fn main() { println!(\"cargo:rustc-link-lib=m\") }\n"), []string{"tokens", "tokens with the library's macros written out", "bytes of literals", "bytes of literals with the library's macros written out", "C libraries, where it needed none"}},
		{"code moved into the library's macro", sevenInGo, withLibrary(shortMacro), moved, []string{"tokens with the library's macros written out", "bytes of literals with the library's macros written out"}},
	} {
		t.Run(test.name, func(t *testing.T) {
			var gained []string
			for _, grown := range g.measured(t, test.golang, test.now).growthFrom(g.measured(t, test.golang, test.before)) {
				gained = append(gained, grown.what)
			}
			if !slices.Equal(gained, test.gains) {
				t.Errorf("it gained %q, want %q", gained, test.gains)
			}
		})
	}
}

func TestALibraryOfOnlyWhatIsUsedMayNotGrowUnexplained(t *testing.T) {
	before := size{crates: 2, libraryLines: 1000, onlyWhatItUses: true}
	for _, test := range []struct {
		name    string
		now     size
		refused bool
	}{
		{"it is as it was", size{crates: 2, libraryLines: 1000, onlyWhatItUses: true}, false},
		{"it shrank", size{crates: 2, libraryLines: 900, onlyWhatItUses: true}, false},
		{"it grew by a line", size{crates: 2, libraryLines: 1001, onlyWhatItUses: true}, true},
		{"it grew by what is explained", size{crates: 2, libraryLines: 1068, onlyWhatItUses: true, explainedLines: 68}, false},
		{"it grew by a line more than is explained", size{crates: 2, libraryLines: 1069, onlyWhatItUses: true, explainedLines: 68}, true},
		{"every program carries the whole library", size{crates: 2, libraryLines: 1068}, false},
	} {
		if grown := test.now.growthFrom(before); (len(grown) > 0) != test.refused {
			t.Errorf("%s: it gained %v, and refused should be %t", test.name, grown, test.refused)
		}
	}
}

const rejects = "GATE_TEST_TRANSLATOR_REJECTS"

func TestMain(m *testing.M) {
	rejected, asked := os.LookupEnv(rejects)
	if !asked {
		os.Exit(m.Run())
	}
	out := os.Args[len(os.Args)-1]
	if slices.Contains(strings.Split(rejected, ","), filepath.Base(out)) {
		os.Exit(1)
	}
	vendor := filepath.Join(out, "vendor")
	if err := errors.Join(os.MkdirAll(vendor, 0o755), os.WriteFile(filepath.Join(vendor, "lib.rs"), []byte("fn used() {}\n"), 0o644)); err != nil {
		panic(err)
	}
}

func TestAProgramTheParentRejectsDoesNotStopTheCount(t *testing.T) {
	g := testGate(t)
	for _, test := range []struct {
		name, rejected string
		counted        bool
		failed         []string
	}{
		{"it rejects none", "", true, nil},
		{"it rejects the first", "first", true, []string{"first"}},
		{"it rejects both", "first,second", false, nil},
	} {
		t.Run(test.name, func(t *testing.T) {
			side := func(rejected string) *translator {
				base := t.TempDir()
				cache := filepath.Join(base, "cache")
				for _, name := range []string{"first", "second"} {
					write(t, filepath.Join(base, "out"), map[string]string{name + "/Cargo.toml": manifest + strings.Replace(needsLibrary, "../", "../../", 1), name + "/main.rs": hello})
				}
				write(t, cache, map[string]string{"gort/Cargo.toml": library, "gort/lib.rs": "fn used() {}\nfn unused() {}\n"})
				return &translator{commit: "HEAD", binary: os.Args[0], golang: []string{rejects + "=" + rejected}, cache: cache, runtime: filepath.Join(cache, "gort"), outputs: filepath.Join(base, "out")}
			}
			before, now := side(test.rejected), side("")
			all := []program{{name: "first", module: t.TempDir(), inModule: "."}, {name: "second", module: t.TempDir(), inModule: "."}}
			failedBefore, failedNow := map[string]error{}, map[string]error{}
			uncounted, err := g.countWhatIsUsed(before, now, all, failedBefore, failedNow)
			if err != nil {
				t.Fatal(err)
			}
			if before.countsWhatIsUsed != test.counted || now.countsWhatIsUsed != test.counted || (uncounted == "") != test.counted {
				t.Errorf("counted %t and %t, and it says %q", before.countsWhatIsUsed, now.countsWhatIsUsed, uncounted)
			}
			if failed := slices.Sorted(maps.Keys(failedBefore)); !slices.Equal(failed, test.failed) || len(failedNow) > 0 {
				t.Errorf("rejected before: %q, now: %v", failed, failedNow)
			}
			if said := (verdict{uncounted: uncounted}).table(); !test.counted && !strings.Contains(said, "library lines weren't counted") {
				t.Errorf("the table says\n%s", said)
			}
		})
	}
}

func TestLibraryLinesAreExplainedByAnIssue(t *testing.T) {
	for messages, want := range map[string]int{
		"Fix a crash\n\nAdds-library-lines: 68, #806\n":                                68,
		"One\n\nAdds-library-lines: 68, #806\n\nTwo\n\nAdds-library-lines: 20, #809\n": 88,
		"Fix a crash\n\nAdds-library-lines: 68\n":                                      0,
		"It says Adds-library-lines: 68, #806 in the middle":                           0,
	} {
		if got, err := explainedIn(messages); err != nil || got != want {
			t.Errorf("%q explains %d lines (%v), want %d", messages, got, err, want)
		}
	}
}

func TestGoThatVariesIsNotCompared(t *testing.T) {
	g := testGate(t)
	for _, test := range []struct {
		name, golang string
		varies       bool
	}{
		{"the same each time", helloInGo, false},
		{"a panic", "package main\n\nfunc main() { panic(\"gone\") }\n", false},
		{"the time", "package main\n\nimport (\n\t\"fmt\"\n\t\"time\"\n)\n\nfunc main() { fmt.Println(time.Now().UnixNano()) }\n", true},
	} {
		t.Run(test.name, func(t *testing.T) {
			module := t.TempDir()
			write(t, module, map[string]string{"go.mod": "module sample\n\ngo 1.27\n", "main.go": test.golang})
			built, err := g.buildGo(program{name: strings.ReplaceAll(test.name, " ", "_"), module: module, inModule: "."})
			if err != nil {
				t.Fatal(err)
			}
			if built.varies != test.varies {
				t.Errorf("varies: %t, want %t", built.varies, test.varies)
			}
		})
	}
}

func TestAProgramThatVariesStillEndsLikeGo(t *testing.T) {
	g := testGate(t)
	const clock = "package main\n\nimport (\n\t\"fmt\"\n\t\"os\"\n\t\"time\"\n)\n\nfunc main() {\n\tnow := time.Now().UnixNano()\n\tfmt.Println(now)\n\tos.Exit(%s)\n}\n"
	program := func(status string) string {
		module := t.TempDir()
		write(t, module, map[string]string{"go.mod": "module sample\n\ngo 1.27\n", "main.go": fmt.Sprintf(clock, status)})
		built, err := g.buildGo(program{name: fmt.Sprintf("status%x", status), module: module, inModule: "."})
		if err != nil {
			t.Fatal(err)
		}
		return built.program
	}
	zero, seven, random := program("0"), program("7"), program("int(now / 1000 % 5)")
	for _, test := range []struct {
		name, golang, translated string
		wrong                    bool
	}{
		{"both end well", zero, zero, false},
		{"only Go ends well", zero, seven, true},
		{"both end with 7", seven, seven, false},
		{"Go ends as it likes", random, seven, false},
	} {
		t.Run(test.name, func(t *testing.T) {
			first, err := runProgram(test.golang)
			if err != nil {
				t.Fatal(err)
			}
			inGo := golang{program: test.golang, printed: first, finishes: true}
			if err := inGo.runAgain(moreRuns); err != nil {
				t.Fatal(err)
			}
			if !inGo.varies {
				t.Fatal("it always prints the same")
			}
			wrong, err := inGo.wrong(test.translated)
			if err != nil {
				t.Fatal(err)
			}
			if (wrong != "") != test.wrong {
				t.Errorf("got the complaint %q", wrong)
			}
		})
	}
	hangs := golang{printed: printed{}, varies: true, finishes: true}
	if hangs.accepts(printed{unfinished: true}) {
		t.Error("a program that never ends passed for one that does")
	}
}

func TestAnOrderGoGivesOnlyInACrowdIsRight(t *testing.T) {
	g := testGate(t)
	const crowded = `package main

import (
	"fmt"
	"os"
	"time"
)

func main() {
	alone := %q
	if err := os.Mkdir(alone, 0o700); err != nil {
		fmt.Print("two\none\nthree\n")
		return
	}
	time.Sleep(20 * time.Millisecond)
	os.Remove(alone)
	fmt.Print("one\ntwo\nthree\n")
}
`
	const prints = "package main\n\nimport \"fmt\"\n\nfunc main() { fmt.Print(%q) }\n"
	program := func(name, source string) golang {
		module := t.TempDir()
		write(t, module, map[string]string{"go.mod": "module sample\n\ngo 1.27\n", "main.go": source})
		built, err := g.buildGo(program{name: name, module: module, inModule: "."})
		if err != nil {
			t.Fatal(err)
		}
		if built.varies {
			t.Fatalf("%s varies when it runs alone", name)
		}
		return built
	}
	steady := program("steady", fmt.Sprintf(prints, "one\ntwo\nthree\n"))
	reordered := program("reordered", fmt.Sprintf(crowded, filepath.Join(t.TempDir(), "taken")))
	for i, test := range []struct {
		name, translated string
		golang           golang
		wrong            bool
	}{
		{"an order Go gave", "two\none\nthree\n", reordered, false},
		{"another order", "three\ntwo\none\n", reordered, false},
		{"another value", "two\none\nfour\n", reordered, true},
		{"a line less", "two\none\n", reordered, true},
		{"another order where Go has only one", "two\none\nthree\n", steady, true},
	} {
		t.Run(test.name, func(t *testing.T) {
			complaint, err := test.golang.wrong(program(fmt.Sprintf("translated%d", i), fmt.Sprintf(prints, test.translated)).program)
			if err != nil {
				t.Fatal(err)
			}
			if (complaint != "") != test.wrong {
				t.Errorf("got the complaint %q", complaint)
			}
		})
	}
}

func TestMacrosAndDataInAProgramsPackagesCount(t *testing.T) {
	g := testGate(t)
	base := t.TempDir()
	side := &translator{outputs: filepath.Join(base, "out"), cache: filepath.Join(base, "cache"), runtime: filepath.Join(base, "cache", "gort"), target: filepath.Join(base, "target")}
	p := program{name: "sample", module: filepath.Join(base, "go"), inModule: "."}
	const depends = "\n[dependencies]\ngort = { path = \"%s\" }\n"
	store := strings.ReplaceAll(library, "\"gort\"", "\"go_sample__store\"") + fmt.Sprintf(depends, "../../gort")
	write(t, base, map[string]string{
		"go/go.mod":                                "module sample\n\ngo 1.27\n",
		"go/main.go":                               "package main\n\nimport \"sample/store\"\n\nfunc main() { store.Show() }\n",
		"go/store/store.go":                        "package store\n\nfunc Show() {}\n",
		"cache/gort/Cargo.toml":                    library,
		"cache/gort/lib.rs":                        longMacro,
		"cache/go/go_sample__store/Cargo.toml":     store,
		"cache/go/go_sample__store/lib.rs":         "pub static TABLE: &[u8] = include_bytes!(\"table.bin\");\npub fn Show() {\n    gort::show!(7);\n}\n",
		"cache/go/go_sample__store/store_go.lines": "\x00" + filepath.ToSlash(filepath.Join(p.module, "store", "store.go")) + "\x00",
		"cache/go/go_sample__store/table.bin":      strings.Repeat("\xff", 100),
		"out/sample/Cargo.toml":                    manifest + "\n[dependencies]\ngo_sample__store = { path = \"../../cache/go/go_sample__store\" }\n",
		"out/sample/main.rs":                       "fn main() {\n    go_sample__store::Show();\n}\n",
	})
	for _, profile := range []string{"check", "dev"} {
		c, err := g.compile(side, p, profile)
		if err != nil {
			t.Fatal(err)
		}
		s, err := g.measure(side, p, c)
		if err != nil {
			t.Fatal(err)
		}
		if s.fromMacros == 0 || s.data != 100 {
			t.Errorf("%s: %d tokens from the library's macros and %d bytes of data", profile, s.fromMacros, s.data)
		}
		if profile == "dev" && c.program == "" {
			t.Error("the program wasn't built")
		}
	}
}

func TestTheEverydayProgramsOnlyGrowInNumber(t *testing.T) {
	const kept, changed, gone, fresh = "handwritten/kept", "handwritten/changed", "handwritten/gone", "handwritten/new"
	earlier, now := t.TempDir(), t.TempDir()
	for name, text := range map[string]string{kept: "package main", changed: "package main", gone: "package main"} {
		write(t, earlier, map[string]string{everydayPrograms + "/" + name + "/main.go": text})
	}
	write(t, now, map[string]string{
		everydayPrograms + "/" + kept + "/main.go":                  "package main",
		everydayPrograms + "/" + kept + "/" + handWritten + "/a.rs": "fn main() {}",
		everydayPrograms + "/" + changed + "/main.go":               "package main // changed",
		everydayPrograms + "/" + fresh + "/main.go":                 "package main",
	})
	all, problems, err := everydayOf(t.TempDir(), earlier, now)
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	for _, p := range all {
		names = append(names, p.name)
	}
	if want := []string{changed, kept, fresh}; !reflect.DeepEqual(names, want) {
		t.Errorf("got the programs %q, want %q", names, want)
	}
	if want := []string{changed + ": its Go or its hand-written Rust changed", gone + ": the program is gone"}; !reflect.DeepEqual(problems, want) {
		t.Errorf("got the problems %q, want %q", problems, want)
	}
}

func TestShardsHoldEveryProgramOnce(t *testing.T) {
	var all []program
	for i := range 10 {
		all = append(all, program{name: fmt.Sprint(i)})
	}
	var seen []program
	for part := range 3 {
		chosen, err := selection{shard: fmt.Sprintf("%d/3", part)}.of(all)
		if err != nil {
			t.Fatal(err)
		}
		seen = append(seen, chosen...)
	}
	slices.SortFunc(seen, func(a, b program) int { return strings.Compare(a.name, b.name) })
	if !slices.Equal(seen, all) {
		t.Errorf("the shards hold %v, want %v", seen, all)
	}
	if _, err := (selection{shard: "3/3"}).of(all); err == nil {
		t.Error("3/3 is no part")
	}
	if _, err := (selection{only: "1,none"}).of(all); err == nil {
		t.Error("an unknown program was not refused")
	}
}

func TestTheGateAndWhatItJudgesAreTouchedApart(t *testing.T) {
	for _, path := range []string{"tools/gate/judge.go", ".github/workflows/gate.yml", ".devcli.toml", "tools/land", everydayPrograms + "/handwritten/9new/main.go"} {
		if what, err := scope([]string{path}); err != nil || what != "judge" {
			t.Errorf("%s: %s %v", path, what, err)
		}
		for _, other := range []string{"rt/src/lib.rs", "cmd/go2rust/main.go", "README.md", "go.mod", "unknown name"} {
			if _, err := scope([]string{path, other}); err == nil {
				t.Errorf("%s landed with %s", path, other)
			}
		}
	}
	for path, want := range map[string]string{"README.md": "docs", "AGENTS.md": "docs", "src/AGENTS.md": "code", "docs/guide.md": "docs", "docs/code.go": "code", "tools/landmark": "code", "docs.md": "code", "tests/hello_world/main.go": "code", "other": "code"} {
		if got, err := scope([]string{path}); err != nil || got != want {
			t.Errorf("%s: %s %v", path, got, err)
		}
	}
}

func TestAHandWrittenProgramStaysMatched(t *testing.T) {
	for _, test := range []struct {
		name        string
		before, now map[string]string
		strays      bool
	}{
		{"it stays", rust(hello), rust(hello), false},
		{"it changes", rust(hello), rust(seven), true},
		{"it gains a file", rust(hello), rust(hello, "sample/build.rs", "fn main() {}\n"), true},
		{"it had never matched", rust(seven), rust(hello + "\n"), false},
		{"it matches at last", rust(seven), rust(hello), false},
	} {
		t.Run(test.name, func(t *testing.T) {
			module, was, is := t.TempDir(), t.TempDir(), t.TempDir()
			write(t, module, map[string]string{"main.go": helloInGo, handWritten + "/main.rs": hello, handWritten + "/Cargo.toml": manifest})
			write(t, was, test.before)
			write(t, is, test.now)
			problems, err := strayed(&translator{outputs: was}, &translator{outputs: is}, program{name: "sample", module: module, inModule: "."})
			if err != nil {
				t.Fatal(err)
			}
			if (len(problems) > 0) != test.strays {
				t.Errorf("got the problems %q", problems)
			}
		})
	}
}

func TestFixtureTable(t *testing.T) {
	all := []program{{name: "same"}, {name: "grew"}, {name: "shrank"}, {name: "broke"}, {name: "new"}}
	no := errors.New("no")
	was := []written{{tokens: 5, lines: 1}, {tokens: 10, lines: 2}, {tokens: 9, lines: 3}, {tokens: 8, lines: 2}, {failed: no}}
	is := []written{{tokens: 5, lines: 1}, {tokens: 14, lines: 2}, {tokens: 7, lines: 3}, {failed: no}, {tokens: 6, lines: 1}}
	want := "broke was translated and no longer is: no\n\nnew is translated now: 6 tokens, 1 lines\n\n" +
		"| fixture | tokens | lines |\n| --- | --- | --- |\n| all of them | 26, was 24 | 6, was 6 |\n| grew | 14, was 10 | 2, was 2 |\n| shrank | 7, was 9 | 3, was 3 |\n"
	report := filepath.Join(t.TempDir(), "report.md")
	if err := reportGrowth(report, all, was, is); err == nil {
		t.Error("a lost and a larger fixture passed")
	}
	header := "| fixture | change | old tokens | new tokens | old lines | new lines |\n| --- | --- | --- | --- | --- | --- |\n"
	if text, err := os.ReadFile(report); err != nil || string(text) != header+"| broke | lost | 8 |  | 2 |  |\n| grew | grew | 10 | 14 | 2 | 2 |\n" {
		t.Errorf("report: %s (%v)", text, err)
	}
	if err := reportGrowth(report, all, was, was); err != nil {
		t.Fatal(err)
	}
	if text, err := os.ReadFile(report); err != nil || string(text) != header {
		t.Errorf("no growth: %s (%v)", text, err)
	}
	if got := fixtureTable(all, was, is); got != want {
		t.Errorf("got\n%s\nwant\n%s", got, want)
	}
}

func TestWhatIsWrittenCountsEveryFile(t *testing.T) {
	g, err := newGate(".", t.TempDir(), 2)
	if err != nil {
		t.Fatal(err)
	}
	module, out := t.TempDir(), t.TempDir()
	write(t, module, map[string]string{"main.go": helloInGo})
	p := program{name: "sample", module: module, inModule: "."}
	write(t, out, rust(hello))
	one, err := g.written(&translator{outputs: out, besideTheGo: true, cache: t.TempDir()}, p, nil)
	if err != nil {
		t.Fatal(err)
	}
	write(t, out, rust(hello, "sample/other.rs", hello))
	two, err := g.written(&translator{outputs: out, besideTheGo: true, cache: t.TempDir()}, p, nil)
	if err != nil {
		t.Fatal(err)
	}
	if one.tokens == 0 || two.tokens != 2*one.tokens || two.lines != 2*one.lines {
		t.Errorf("one file is %+v and the same file twice is %+v", one, two)
	}
}

func builtTranslator(t *testing.T) *translator {
	t.Helper()
	base := t.TempDir()
	side := &translator{binary: filepath.Join(base, executable("go2rust")), cache: filepath.Join(base, "cache"), runtime: filepath.Join(base, "cache", "gort"), outputs: filepath.Join(base, "programs")}
	if _, err := run(command{name: "go", args: []string{"build", "-o", side.binary, "go2rust/cmd/go2rust"}}); err != nil {
		t.Fatal(err)
	}
	return side
}

func moduleOf(t *testing.T, name, path string, packages map[string]string) program {
	t.Helper()
	dir := t.TempDir()
	files := map[string]string{"go.mod": "module " + path + "\n\ngo 1.27\n"}
	var imports string
	for _, folder := range slices.Sorted(maps.Keys(packages)) {
		files[folder+"/"+filepath.Base(folder)+".go"] = packages[folder]
		imports += fmt.Sprintf("import _ %q\n", path+"/"+folder)
	}
	files["main.go"] = "package main\n\n" + imports + "\nfunc main() {}\n"
	write(t, dir, files)
	return program{name: name, module: dir, inModule: "."}
}

func TestAProgramsPackagesAreFoundWhateverTheirCratesAreNamed(t *testing.T) {
	side := builtTranslator(t)
	packages := map[string]string{
		"plain":           "package plain\n\nfunc F() int { return 1 }\n",
		"with_underscore": "package with_underscore\n\nfunc F() int { return 1 }\n",
		"a/path/of/more/than/fifty/characters/in/all": "package all\n\nfunc F() int { return 1 }\n",
		"documented":  "// Package documented has no code.\npackage documented\n",
		"onlyatype":   "package onlyatype\n\ntype T struct{ A int }\n",
		"onlyaconst":  "package onlyaconst\n\nconst C = 1\n",
		"namesplain":  "package namesplain\n\n//line ../plain/plain.go:3\nfunc F() int { return 1 }\n",
		"plain/below": "package below\n\nfunc F() int { return 1 }\n",
	}
	p := moduleOf(t, "sample", "example.com/sample", packages)
	if err := side.translate(p); err != nil {
		t.Fatal(err)
	}
	own, err := side.ownPackages(p)
	if err != nil {
		t.Fatal(err)
	}
	folders := map[string]bool{}
	for _, crate := range own {
		sources, err := filepath.Glob(filepath.Join(crate, "*_go.rs"))
		if err != nil || len(sources) != 1 {
			t.Fatalf("%s was translated from %q, %v", crate, sources, err)
		}
		folders[strings.TrimSuffix(filepath.Base(sources[0]), "_go.rs")] = true
	}
	for folder := range packages {
		if !folders[filepath.Base(folder)] {
			t.Errorf("%s isn't among the program's packages %q", folder, own)
		}
	}
	if len(own) != len(packages) {
		t.Errorf("%d packages have the crates %q", len(packages), own)
	}
}

func TestFixturesThatShareAPathAreMeasuredApart(t *testing.T) {
	g := testGate(t)
	side := builtTranslator(t)
	const path = "example.com/shared"
	short := map[string]string{"dep": "package dep\n\nfunc F() int { return 1 }\n"}
	long := map[string]string{"dep": short["dep"] + "\nfunc G() int { return 2 + 3 + 4 }\n"}
	other := moduleOf(t, "third", path, map[string]string{"dep": long["dep"]})
	write(t, other.module, map[string]string{"dep/more.go": "package dep\n\nfunc H() int { return 5 }\n"})
	all := []program{moduleOf(t, "first", path, short), moduleOf(t, "second", path, long), other}
	alone := make([]written, len(all))
	for i, p := range all {
		sizes, err := g.writtenFor(side, []program{p})
		if err != nil {
			t.Fatal(err)
		}
		alone[i] = sizes[0]
	}
	if alone[0].tokens >= alone[1].tokens || alone[1].tokens >= alone[2].tokens {
		t.Fatalf("the programs should grow: %+v", alone)
	}
	for range 2 {
		together, err := g.writtenFor(side, slices.Concat(all, all[:1]))
		if err != nil {
			t.Fatal(err)
		}
		if !slices.Equal(together, slices.Concat(alone, alone[:1])) {
			t.Errorf("alone they are %+v and together %+v", alone, together)
		}
	}
}

func TestAFixtureThatWasRightStaysRightAndPlain(t *testing.T) {
	g, err := newGate(".", t.TempDir(), 2)
	if err != nil {
		t.Fatal(err)
	}
	if err := g.buildTruth(); err != nil {
		t.Fatal(err)
	}
	for _, test := range []struct {
		name, printed       string
		hadLibrary, refused bool
		wrong               error
	}{
		{"it was right", "hello world", false, true, nil},
		{"it was wrong", "hello", false, false, nil},
		{"it had a library already", "hello world", true, false, nil},
		{"wrong despite keeping its library", "hello world", true, true, errors.New("wrong")},
		{"listed but fixed", "hello world", true, true, errors.New("wrong")},
		{"wrong on both sides", "hello", true, false, errors.New("wrong")},
		{"no repository", "hello world", true, false, errors.New("wrong")},
		{"Cargo offline", "hello world", true, false, errors.New("wrong")},
	} {
		t.Run(test.name, func(t *testing.T) {
			module, out, translated := t.TempDir(), t.TempDir(), t.TempDir()
			write(t, module, map[string]string{"go.mod": "module sample\n\ngo 1.24\n", "main.go": helloInGo, "expected_output.txt": "hello world\n"})
			write(t, translated, rust(strings.Replace(hello, "hello world", test.printed, 1)))
			binary := filepath.Join(t.TempDir(), "translate")
			script := "#!/bin/sh\nfor last; do :; done\nmkdir -p \"$last\" && cp -R '" + filepath.Join(translated, "sample") + "/.' \"$last\"\n"
			if err := os.WriteFile(binary, []byte(script), 0o755); err != nil {
				t.Fatal(err)
			}
			before := &translator{outputs: out, cache: t.TempDir(), target: t.TempDir(), binary: binary, besideTheGo: true}
			if test.name == "listed but fixed" {
				saved := g.truth
				g.truth = filepath.Join(t.TempDir(), "go-truth")
				defer func() { g.truth = saved }()
				if err := os.WriteFile(g.truth, []byte("#!/bin/sh\nexit 4\n"), 0755); err != nil {
					t.Fatal(err)
				}
			}
			if test.name == "no repository" {
				saved := g.source
				g.source = t.TempDir()
				defer func() { g.source = saved }()
			}
			if test.name == "Cargo offline" {
				if err := os.WriteFile(filepath.Join(filepath.Dir(binary), "cargo"), []byte("#!/bin/sh\necho download failed >&2\nexit 101\n"), 0755); err != nil {
					t.Fatal(err)
				}
				t.Setenv("PATH", filepath.Dir(binary)+":"+os.Getenv("PATH"))
			}
			problems, err := g.fixtureRegressions(before, []program{{name: "sample", module: module, inModule: "."}},
				[]written{{usesLibrary: test.hadLibrary}}, []written{{usesLibrary: true, wrong: test.wrong}})
			if test.name == "no repository" || test.name == "Cargo offline" {
				if err == nil || !strings.Contains(err.Error(), "could not check") {
					t.Fatalf("wanted a checker failure, got %v", err)
				}
				return
			}
			if err != nil {
				t.Fatal(err)
			}
			if (len(problems) > 0) != test.refused {
				t.Errorf("got the problems %q", problems)
			}
		})
	}
}

func TestNamesALibrary(t *testing.T) {
	for text, want := range map[string]bool{
		manifest:                        false,
		manifest + "\n[dependencies]\n": false,
		manifest + "\n[dependencies]\n\n[workspace]\n":                     false,
		manifest + "\n[dependencies]\ngort = { path = \"../gort\" }\n":     true,
		manifest + "\n[build-dependencies]\ngort-positions = \"1\"\n":      true,
		manifest + "\n[dependencies.gort]\npath = \"../gort\"\n":           true,
		manifest + "\n[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n": true,
	} {
		if got := namesALibrary.MatchString(text); got != want {
			t.Errorf("%q: got %v", text, got)
		}
	}
}

func TestStandaloneGrowthBesideUnchangedCachedRust(t *testing.T) {
	g := testGate(t)
	p := program{name: "sample", module: t.TempDir(), inModule: "."}
	write(t, p.module, map[string]string{"main.go": helloInGo})
	root := t.TempDir()
	side := &translator{outputs: filepath.Join(root, "out"), cache: filepath.Join(root, "cache"), runtime: filepath.Join(root, "cache", "gort"), standalone: true, countsWhatIsUsed: true}
	write(t, side.outputs, rust(hello))
	write(t, side.whole(), rust(hello))
	before, err := g.measure(side, p, compiled{})
	if err != nil {
		t.Fatal(err)
	}
	for name, text := range map[string]string{"lib/extra.rs": hello, "lib/Cargo.toml": manifest, "bin/data": "added", "vendor/lib/new.unknown": "added", "vendor/lib/extra.rs": hello, "lib/.go2rust-files-more": "x", "other.lines.old": "x"} {
		path := filepath.Join(side.whole(), p.name, name)
		write(t, side.whole(), map[string]string{p.name + "/" + name: text})
		now, err := g.measure(side, p, compiled{})
		if err != nil {
			t.Fatal(err)
		}
		if len(now.growthFrom(before)) == 0 {
			t.Errorf("only the standalone output grew by %s", name)
		}
		if err := os.Remove(path); err != nil {
			t.Fatal(err)
		}
	}
	write(t, side.whole(), map[string]string{"sample/vendor/lib/Cargo.toml": manifest})
	vendored, err := g.measure(side, p, compiled{})
	if err != nil || len(vendored.growthFrom(before)) != 0 || vendored.standalone.vendorBytes != len(manifest) {
		t.Fatalf("vendor manifest: %+v, %v", vendored.standalone, err)
	}
	write(t, side.whole(), map[string]string{"sample/.go2rust-files": "index", "sample/main.lines": "table"})
	now, err := g.measure(side, p, compiled{})
	if err != nil || len(now.growthFrom(before)) != 0 || now.standalone.metadata != 10 {
		t.Fatalf("count metadata without refusing it: %+v, %v", now.standalone, err)
	}
	write(t, side.output(p), map[string]string{"main.lines": "table"})
	cached, err := g.measure(side, p, compiled{read: []string{filepath.Join(side.output(p), "main.lines")}})
	if err != nil || len(cached.growthFrom(before)) != 0 || cached.metadata != 5 {
		t.Fatalf("cached metadata: %+v, %v", cached, err)
	}
	for _, code := range []string{`include!("main.lines");`, `include!(concat!("foo", ".lines"));`, `#[path = "../.go2rust-files"] mod hidden;`} {
		write(t, side.whole(), map[string]string{"sample/vendor/lib.rs": code})
		if _, err := g.measure(side, p, compiled{}); err == nil || !strings.Contains(err.Error(), "includes metadata") {
			t.Errorf("%s: %v", code, err)
		}
	}
}
