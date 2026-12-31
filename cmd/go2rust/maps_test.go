package main

import (
	"maps"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
	"testing"
)

const startOfMaps = "go_internal_runtime_maps::init();"

var startsMapsFirst = regexp.MustCompile(`DONE\.call_once\(\|\| \{\n(        #\[cfg\([^\n]*\)\]\n)?        ` + regexp.QuoteMeta(startOfMaps))

var namesAMap = regexp.MustCompile(`\bgort::Map\b|\bsync::Map\b|\bHashTrieMap\b|\bmaps::[A-Z]|\bmaphash::[A-Z]`)

func TestOnlyPackagesThatUseMapsStartThem(t *testing.T) {
	for _, test := range []struct {
		name, main    string
		more          map[string]string
		programStarts bool
		starting      string
	}{
		{"Windows's own library", "import (\n\t\"fmt\"\n\t\"os\"\n)\n\nfunc main() {\n\tdefer fmt.Println(\"!\")\n\tos.Exit(3)\n}\n", nil, false, "internal/syscall/windows/sysdll"},
		{"a synchronized map", "import \"mime\"\n\nfunc main() { println(mime.TypeByExtension(\".html\")) }\n", nil, false, "internal/sync"},
		{"a hash", "import \"hash/maphash\"\n\nfunc main() { println(maphash.Comparable(maphash.MakeSeed(), 1) != 0) }\n", nil, true, "hash/maphash"},
		{"Go's maps under reflect", "import \"reflect\"\n\nfunc main() { println(reflect.ValueOf(1).Len()) }\n", nil, false, "reflect"},
		{"a named map of the library", "import \"net/url\"\n\nfunc main() { println(len(url.Values{})) }\n", nil, true, "net/url"},
		{"a library function over the program's map", "import (\n\t\"maps\"\n\t\"slices\"\n)\n\nfunc main() { println(len(maps.Collect(slices.All([]int{1})))) }\n", nil, true, ""},
		{"a map in another package of the program", "import \"program/words\"\n\nfunc main() { println(words.Count()) }\n",
			map[string]string{"words/words.go": "package words\n\nvar all = map[string]int{\"a\": 1}\n\nfunc Count() int { return len(all) }\n"}, true, ""},
	} {
		t.Run(test.name, func(t *testing.T) {
			sources := map[string]string{"main.go": "package main\n\n" + test.main}
			for name, text := range test.more {
				sources[name] = text
			}
			files := translatedModule(t, oneOfEach, sources)
			if got := strings.Contains(files["main.rs"], startOfMaps); got != test.programStarts {
				t.Errorf("the program starts maps: %v, want %v:\n%s", got, test.programStarts, files["main.rs"])
			}
			if got := strings.Contains(files["Cargo.toml"], "go_internal_runtime_maps"); got != test.programStarts {
				t.Errorf("the program names the maps' crate: %v, want %v:\n%s", got, test.programStarts, files["Cargo.toml"])
			}
			if test.starting != "" && !strings.Contains(files["vendor/go/std/"+test.starting+"/lib.rs"], startOfMaps) {
				t.Errorf("%s does not start maps", test.starting)
			}
			if test.programStarts && !startsMapsFirst.MatchString(files["main.rs"]) {
				t.Errorf("the program starts maps after something else:\n%s", files["main.rs"])
			}
			for name, text := range files {
				folder, library := strings.CutPrefix(filepath.ToSlash(filepath.Dir(name)), "vendor/go/std/")
				if !library || folder == "internal/runtime/maps" || filepath.Ext(name) != ".rs" || !namesAMap.MatchString(text) {
					continue
				}
				if root := files["vendor/go/std/"+folder+"/lib.rs"]; !startsMapsFirst.MatchString(root) {
					t.Errorf("%s names a map, and its package does not start maps first:\n%s", name, root)
				}
			}
		})
	}
}

func TestLibraryPackagesStartTheirOwnMaps(t *testing.T) {
	src, out := writeModule(t, map[string]string{
		"go.mod":       "module program\n\ngo 1.27\n",
		"main.go":      "package main\n\nimport (\n\t\"mime\"\n\n\t\"program/last\"\n)\n\nfunc main() {\n\tprintln(mime.TypeByExtension(\".html\"))\n\tprintln(last.Type)\n}\n",
		"last/last.go": "package last\n\nimport \"mime\"\n\nvar Type = mime.TypeByExtension(\".css\")\n",
	}), filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error {
		return runWhole(src, out, savedForTests, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(err)
	}
	if strings.Contains(readTree(t, out)["main.rs"], startOfMaps) {
		t.Fatal("the program starts maps, so this shows nothing about the library")
	}
	run := exec.Command("cargo", "run", "--quiet")
	run.Dir = out
	const want = "text/html; charset=utf-8\ntext/css; charset=utf-8\n"
	if printed, err := run.CombinedOutput(); err != nil || string(printed) != want {
		t.Errorf("cargo run gives %v and prints:\n%s\nwant:\n%s", err, printed, want)
	}
}

func TestAPackageWithNothingButMapsToStartIsStarted(t *testing.T) {
	const early = "package early\n\nvar K = f()\n\nfunc f() int { return 4 }\n"
	counting := func(name, imports, body string) string {
		return "package " + name + "\n\n" + imports + "func Count(s string) int {\n" + body + "}\n"
	}
	const count = "\tm := map[rune]int{}\n\tfor _, r := range s {\n\t\tm[r]++\n\t}\n\treturn len(m)\n"
	for _, test := range []struct {
		name, main            string
		more                  map[string]string
		want                  string
		starts                []string
		dependsOnTheProcessor []string
	}{
		{"a library", "import (\n\t\"example.org/dep\"\n\t\"program/early\"\n)\n\nfunc main() { println(early.K, dep.Count(\"zz\")) }\n",
			map[string]string{"dep/dep.go": counting("dep", "", count)}, "4 1\n", []string{"go_example_org__dep", "go_program_early"}, nil},
		{"a library behind another", "import (\n\t\"example.org/dep\"\n\t\"program/early\"\n)\n\nfunc main() { println(early.K, dep.Count(\"zz\")) }\n",
			map[string]string{
				"dep/dep.go":     counting("dep", "import \"example.org/dep/in\"\n\n", "\tm := map[int]bool{in.Count(s): true}\n\treturn len(m)\n"),
				"dep/in/in.go":   counting("in", "", count),
				"dep/not/not.go": counting("not", "", count),
			}, "4 1\n", []string{"go_example_org__dep", "go_program_early"}, nil},
		{"a library behind one with a variable", "import \"example.org/dep\"\n\nfunc main() { println(dep.K, dep.Count(\"zz\")) }\n",
			map[string]string{
				"dep/dep.go":   counting("dep", "import \"example.org/dep/in\"\n\nvar K = in.Count(\"ab\")\n\n", "\treturn in.Count(s)\n"),
				"dep/in/in.go": counting("in", "", count),
			}, "2 1\n", []string{"go_example_org__dep"}, nil},
		{"Go's library", "import (\n\t\"debug/pe\"\n\n\t\"program/early\"\n)\n\nfunc main() {\n\t_, err := new(pe.File).DWARF()\n\tprintln(early.K, err != nil)\n}\n",
			nil, "4 true\n", []string{"go_program_early", "go_debug_pe"},
			[]string{"go_internal_abi", "go_internal_runtime_maps", "go_internal_strconv"}},
	} {
		t.Run(test.name, func(t *testing.T) {
			sources := map[string]string{
				"go.mod":         "module program\n\ngo 1.27\n\nrequire example.org/dep v0.0.0\n\nreplace example.org/dep => ./dep\n",
				"dep/go.mod":     "module example.org/dep\n\ngo 1.27\n",
				"early/early.go": early,
				"main.go":        "package main\n\n" + test.main,
			}
			maps.Copy(sources, test.more)
			src, out := writeModule(t, sources), filepath.Join(t.TempDir(), "out")
			if _, err := printedBy(t, func() error {
				return runWhole(src, out, savedForTests, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
			}); err != nil {
				t.Fatal(err)
			}
			var started []string
			for line := range strings.Lines(readTree(t, out)["start_packages.rs"]) {
				if name, ok := strings.CutSuffix(strings.TrimSpace(line), "::init();"); ok {
					started = append(started, name)
				}
			}
			started = slices.DeleteFunc(started, func(name string) bool { return slices.Contains(test.dependsOnTheProcessor, name) })
			if !slices.Equal(started, test.starts) {
				t.Errorf("the program starts %v, want %v", started, test.starts)
			}
			run := exec.Command("cargo", "run", "--quiet")
			run.Dir = out
			if printed, err := run.CombinedOutput(); err != nil || string(printed) != test.want {
				t.Errorf("cargo run gives %v and prints:\n%s\nwant:\n%s", err, printed, test.want)
			}
		})
	}
}

func TestADeferredPrintKeepsGoSName(t *testing.T) {
	calls := map[string]string{"Print": "(1)", "Println": "(1)", "Printf": "(\"%d\", 1)"}
	var body strings.Builder
	for _, name := range slices.Sorted(func(yield func(string) bool) {
		for name := range calls {
			if !yield(name) {
				return
			}
		}
	}) {
		body.WriteString("\tdefer fmt." + name + calls[name] + "\n\tgo fmt." + name + calls[name] + "\n")
	}
	text := translatedModule(t, oneOfEach[:1], map[string]string{
		"main.go": "package main\n\nimport \"fmt\"\n\nfunc main() {\n" + body.String() + "}\n",
	})["main_go.rs"]
	if !strings.Contains(text, "use gort::fmt;") || strings.Contains(text, "\"gort::") {
		t.Errorf("the program does not print with the runtime under Go's names:\n%s", text)
	}
	for name := range calls {
		if !strings.Contains(text, "defers.push(\"fmt."+name+"\"") {
			t.Errorf("a deferred fmt.%s is not named so:\n%s", name, text)
		}
	}
}
