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
	side := &translator{outputs: base, standalone: true, cache: filepath.Join(base, "cache")}
	write(t, base, map[string]string{"go/main.go": golang})
	write(t, base, files)
	s, err := g.measure(side, program{name: "sample", module: filepath.Join(base, "go"), inModule: "."}, nil)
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
	const generated, lost = "comments that aren't in its Go", "comments of its Go left out"
	for _, test := range []struct {
		name, golang string
		before, now  map[string]string
		gains        []string
	}{
		{"nothing", sevenInGo, rust(seven), rust(seven), nil},
		{"a trailing comma", sevenInGo, rust(strings.Replace(seven, `"{total}"`, `"{}", total`, 1)), rust(strings.Replace(seven, `"{total}"`, `"{}", total,`, 1)), nil},
		{"a string on 606 lines", sevenInGo, rust(seven), rust(strings.Replace(seven, `"{total}"`, "\"\\\n"+strings.Repeat("        \\\n", 602)+"        {total}\"", 1)), []string{"lines"}},
		{"another name", sevenInGo, rust(seven), rust(strings.ReplaceAll(seven, "total", "_t117")), []string{"names that aren't in its Go"}},
		{"another name inside a macro's call", sevenInGo, rust(strings.Replace(seven, `"{total}"`, `"{}", { let total = 8; total - 1 }`, 1)), rust(strings.Replace(seven, `"{total}"`, `"{}", { let _t1 = 8; _t1 - 1 }`, 1)), []string{"names that aren't in its Go"}},
		{"a lost comment", "// Keep this!\n" + sevenInGo, rust("// Keep this!\n" + seven), rust(seven), []string{lost}},
		{"a comment lost for one found", "// One\n// Two\n" + sevenInGo, rust("// One\n" + seven), rust("// Two\n" + seven), []string{lost}},
		{"one lost copy", "// Again\n// Again\n" + sevenInGo, rust("// Again\n// Again\n" + seven), rust("// Again\n" + seven), []string{lost}},
		{"comment punctuation", "// Careful!\n" + sevenInGo, rust("// Careful!\n" + seven), rust("// Careful\n" + seven), []string{generated, lost}},
		{"comment swap", "// again\n// Try again now\n" + sevenInGo, rust("// again\n// Try again now\n" + seven), rust("// Try again now\n// again\n" + seven), nil},
		{"comment rewrapped", "/* Read this again */\n" + sevenInGo, rust("// Read this again\n\n" + seven), rust("    // Read this\n    // again\n" + seven), nil},
		{"comments", sevenInGo, rust(seven), rust(strings.Replace(seven, "    let", "    // generated control-flow boundary\n    let", 1)), []string{"lines", generated}},
		{"padding in hello world", helloInGo, rust(hello), rust(hello + "\n#[allow(dead_code)]\nfn unused_padding(value: usize) -> usize {\n    value.wrapping_add(0)\n}\n"), []string{"tokens", "lines", "names that aren't in its Go"}},
		{"another file", helloInGo, rust(hello), rust(hello, "sample/lib/extra.rs", hello), []string{"tokens", "lines"}},
		{"a longer Cargo.toml", helloInGo, rust(hello), map[string]string{"sample/main.rs": hello, "sample/Cargo.toml": manifest + "\n[profile.dev]\ndebug = false\n"}, nil},
		{"a library no longer than it was", helloInGo, rust(hello, "sample/vendor/lib/a.rs", hello), rust(hello, "sample/vendor/other/b.rs", hello), nil},
		{"a library over its limit", helloInGo, rust(hello), rust(hello, "sample/vendor/lib/a.rs", hello+hello), []string{"library lines, where 0 are allowed"}},
	} {
		t.Run(test.name, func(t *testing.T) {
			var gained []string
			for _, grown := range g.measured(t, test.golang, test.now).growthFrom(g.measured(t, test.golang, test.before), 3) {
				gained = append(gained, grown.what)
			}
			if !slices.Equal(gained, test.gains) {
				t.Errorf("it gained %q, want %q", gained, test.gains)
			}
		})
	}
}

func TestALibraryStaysUnderItsLimitOrShrinks(t *testing.T) {
	for _, test := range []struct {
		name            string
		was, limit, now int
		asks            bool
	}{
		{"it grew up to its limit", 1000, 1050, 1050, false},
		{"it grew past its limit", 1000, 1050, 1051, true},
		{"it is over its limit and grew", 1100, 1050, 1101, true},
		{"it is over its limit and stayed", 1100, 1050, 1100, false},
		{"it is over its limit and shrank", 1100, 1050, 1060, false},
		{"it had none", 0, 0, 1, true},
		{"it had shrunk and grew a little", 400, 1050, 420, false},
		{"it had shrunk and grew back", 400, 1050, 1000, true},
	} {
		if grown := (size{libraryLines: test.now}).growthFrom(size{libraryLines: test.was}, test.limit); (len(grown) > 0) != test.asks {
			t.Errorf("%s: it gained %v, and it should ask: %t", test.name, grown, test.asks)
		}
	}
}

func TestAPackageFromOutsideCounts(t *testing.T) {
	g := testGate(t)
	inside := rust(hello, "sample/vendor/lib/Cargo.toml", "[package]\nname = \"lib\"\nversion = \"0.1.0\"\n", "sample/vendor/lib/src/lib.rs", "")
	inside["sample/Cargo.toml"] += "\n[dependencies]\nlib = { path = \"vendor/lib\" }\n"
	outside := maps.Clone(inside)
	outside["sample/Cargo.toml"] += "libc = \"0.2\"\n"
	measured := func(files map[string]string) size {
		base := t.TempDir()
		write(t, base, files)
		write(t, base, map[string]string{"go/main.go": helloInGo})
		s, err := g.sizeOf(&translator{outputs: base, standalone: true, cache: filepath.Join(base, "cache")}, program{name: "sample", module: filepath.Join(base, "go"), inModule: "."})
		if err != nil {
			t.Fatal(err)
		}
		return s
	}
	before, now := measured(inside), measured(outside)
	if len(before.outside) != 0 || !slices.Equal(now.outside, []string{"libc"}) || len(now.growthFrom(before, 0)) != 1 {
		t.Errorf("%q came from outside and then %q", before.outside, now.outside)
	}
	if swapped := now.growthFrom(size{tokens: now.tokens, lines: now.lines, libraryLines: now.libraryLines, outside: []string{"other"}}, 0); len(swapped) != 1 {
		t.Errorf("another package from outside took the place of one, and it gained %v", swapped)
	}
}

func TestOneProgramIsJudged(t *testing.T) {
	g := testGate(t)
	module := t.TempDir()
	write(t, module, map[string]string{"go.mod": "module sample\n\ngo 1.24\n", "main.go": helloInGo})
	p := program{name: "sample", module: module, inModule: "."}
	inGo, err := g.buildGo(p)
	if err != nil {
		t.Fatal(err)
	}
	wrong := strings.Replace(hello, "hello world", "hello", 1)
	longer := strings.Replace(wrong, "}", "    println!();\n}", 1)
	untranslated := errors.New("it isn't translated")
	for _, test := range []struct {
		name                    string
		before, now             map[string]string
		failedBefore, failedNow error
		behavior                string
		refused, grew, measured bool
	}{
		{"it stayed right", rust(hello), rust(hello), nil, nil, "right", false, false, true},
		{"it became wrong", rust(hello), rust(wrong), nil, nil, "wrong", true, false, true},
		{"it stayed wrong", rust(wrong), rust(wrong), nil, nil, "wrong, as before", false, false, true},
		{"it stayed wrong and grew", rust(wrong), rust(longer), nil, nil, "wrong, as before", false, true, true},
		{"it was fixed and grew", rust("fn main() {}\n"), rust(hello), nil, nil, "right", false, true, true},
		{"it no longer compiles", rust(hello), rust("fn main() { nothing() }\n"), nil, nil, "wrong", true, false, true},
		{"it is no longer translated", rust(hello), nil, nil, untranslated, "wrong", true, false, false},
		{"it is translated by neither", nil, nil, untranslated, untranslated, "wrong, as before", false, false, false},
		{"it is translated now", nil, rust(hello, "sample/vendor/a.rs", hello), untranslated, nil, "right", false, false, false},
		{"it is translated now with a library over its limit", nil, rust(hello, "sample/vendor/a.rs", hello+hello), untranslated, nil, "right", false, true, false},
	} {
		t.Run(test.name, func(t *testing.T) {
			side := func(files map[string]string) *translator {
				out := t.TempDir()
				write(t, out, files)
				return &translator{outputs: out, target: t.TempDir(), cache: t.TempDir(), standalone: true}
			}
			r, problem, grown, err := g.judgeProgram(side(test.before), side(test.now), p, &inGo, test.failedBefore, test.failedNow, 3)
			if err != nil {
				t.Fatal(err)
			}
			if r.behavior != test.behavior || r.measured != test.measured || (problem != "") != test.refused || (len(grown) > 0) != test.grew {
				t.Errorf("it is %q, measured: %t, refused for %q, and gained %v", r.behavior, r.measured, problem, grown)
			}
		})
	}
}

func TestOnlyWhatWasWrittenCanFailToCompile(t *testing.T) {
	for id, written := range map[string]bool{"path+file:///out#sample@0.1.0": true, "registry+https://github.com/rust-lang/crates.io-index#libc@0.2.0": false} {
		message := fmt.Sprintf(`{"reason":"compiler-message","package_id":%q,"message":{"level":"error","rendered":"no"}}`, id)
		if got := errorsIn([]byte(message)) != ""; got != written {
			t.Errorf("an error in %s counts against the program: %t", id, got)
		}
	}
}

func TestHelloWorldMayNeverGrow(t *testing.T) {
	var v verdict
	grown := size{tokens: 13}.growthFrom(size{tokens: 12}, 0)
	v.grew("gobyexample/for", grown)
	if len(v.growth) != 1 || v.refusal() != nil {
		t.Errorf("a program that grows waits for a yes, but got %+v", v)
	}
	v.grew(helloWorld, grown)
	if len(v.growth) != 1 || v.refusal() == nil {
		t.Errorf("hello world is refused if it grows, but got %+v", v)
	}
}

func TestEveryProgramHasALibraryLimit(t *testing.T) {
	g := testGate(t)
	text, err := os.ReadFile(filepath.Join(g.source, libraryLimits))
	if err != nil {
		t.Fatal(err)
	}
	limits, err := limitsIn(string(text))
	if err != nil {
		t.Fatal(err)
	}
	if limits[helloWorld] != 0 {
		t.Error("hello world needs no library")
	}
	all, err := everyday(g.source)
	if err != nil {
		t.Fatal(err)
	}
	for _, p := range all {
		if _, listed := limits[p.name]; !listed {
			t.Errorf("%s has no limit in %s", p.name, libraryLimits)
		}
		delete(limits, p.name)
	}
	if len(limits) > 0 {
		t.Errorf("%s limits programs that aren't there: %v", libraryLimits, limits)
	}
	for _, text := range []string{"a\n", "a\tmany\n", "a\t1\na\t2\n", "a\t1\t2\n"} {
		if _, err := limitsIn(text); err == nil {
			t.Errorf("%q passed for a list of limits", text)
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

func TestOnlyAProgramThatStartsGoroutinesMayPrintInAnotherOrder(t *testing.T) {
	g := testGate(t)
	build := func(t *testing.T, imports, body string) golang {
		module := t.TempDir()
		write(t, module, map[string]string{"go.mod": "module sample\n\ngo 1.27\n", "main.go": fmt.Sprintf("package main\n\nimport (\n\t\"fmt\"\n%s)\n\nfunc main() {\n%s}\n", imports, body)})
		built, err := g.buildGo(program{name: filepath.Base(module), module: module, inModule: "."})
		if err != nil {
			t.Fatal(err)
		}
		if built.varies {
			t.Fatal("Go's output varies")
		}
		return built
	}
	prints := func(text string) string { return fmt.Sprintf("\tfmt.Print(%q)\n", text) }
	const inOrder = "1\n2\n3\n"
	const waits = "\tdone := make(chan bool)\n\t%s func() { fmt.Print(\"1\\n2\\n3\\n\"); close(done) }%s\n\t<-done\n"
	for _, golang := range []struct {
		name, imports, body string
		mayReorder          bool
	}{
		{"no goroutines", "", prints(inOrder), false},
		{"a go statement", "", fmt.Sprintf(waits, "go", "()"), true},
		{"a timer", "\t\"time\"\n", fmt.Sprintf(waits, "time.AfterFunc(0,", ")"), true},
		{"a wait group", "\t\"sync\"\n", "\tvar all sync.WaitGroup\n\tfor i := range 3 {\n\t\tall.Go(func() { fmt.Println(i + 1) })\n\t}\n\tall.Wait()\n", true},
	} {
		t.Run(golang.name, func(t *testing.T) {
			built := build(t, golang.imports, golang.body)
			for _, test := range []struct {
				name, translated string
				wrong            bool
			}{
				{"the same order", inOrder, false},
				{"another order", "2\n1\n3\n", !golang.mayReorder},
				{"another value", "1\n2\n4\n", true},
				{"a line less", "1\n2\n", true},
				{"lines run together", "1\n23\n", true},
				{"another order and no last newline", "3\n1\n2", true},
			} {
				complaint, err := built.wrong(build(t, "", prints(test.translated)).program)
				if err != nil {
					t.Fatal(err)
				}
				if (complaint != "") != test.wrong {
					t.Errorf("%s: got the complaint %q", test.name, complaint)
				}
			}
		})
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

func TestFixtureTable(t *testing.T) {
	all := []program{{name: "same"}, {name: "grew"}, {name: "shrank"}, {name: "broke"}, {name: "new"}}
	no := errors.New("no")
	was := []written{{size: size{tokens: 5, lines: 1}}, {size: size{tokens: 10, lines: 2}}, {size: size{tokens: 9, lines: 3}}, {size: size{tokens: 8, lines: 2}}, {failed: no}}
	is := []written{{size: size{tokens: 5, lines: 1}}, {size: size{tokens: 14, lines: 2}}, {size: size{tokens: 7, lines: 3}}, {failed: no}, {size: size{tokens: 6, lines: 1}}}
	want := "broke was translated and no longer is: no\n\nnew is translated now: 6 tokens, 1 lines\n\n" +
		"| fixture | tokens | lines |\n| --- | --- | --- |\n| all of them | 26, was 24 | 6, was 6 |\n| grew | 14, was 10 | 2, was 2 |\n| shrank | 7, was 9 | 3, was 3 |\n"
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
		if !reflect.DeepEqual(together, slices.Concat(alone, alone[:1])) {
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
	}{
		{"it was right", "hello world", false, true},
		{"it was wrong", "hello", false, false},
		{"it had a library already", "hello world", true, false},
		{"listed but fixed", "hello world", false, true},
		{"no repository", "hello world", false, false},
		{"Cargo offline", "hello world", false, false},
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
				[]written{{usesLibrary: test.hadLibrary}}, []written{{usesLibrary: true}})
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
