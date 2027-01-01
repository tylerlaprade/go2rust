package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"testing"
)

func copyLinesNaming(t *testing.T, names []string, from, to string) int {
	t.Helper()
	source, err := os.ReadFile(from)
	if err != nil {
		t.Fatal(err)
	}
	edited, err := os.ReadFile(to)
	if err != nil {
		t.Fatal(err)
	}
	const nothingToStart, start = "    DONE.call_once(|| {});", "    DONE.call_once(|| {\n    });"
	theirs, ours := strings.Split(string(source), "\n"), strings.Split(strings.Replace(string(edited), nothingToStart, start, 1), "\n")
	copied := 0
	for i, line := range theirs {
		if slices.ContainsFunc(names, func(name string) bool { return strings.Contains(line, name) }) {
			once := func(line string) int {
				at := slices.Index(ours, line)
				if at >= 0 && slices.Contains(ours[at+1:], line) {
					return -1
				}
				return at
			}
			at := once(theirs[i-1]) + 1
			if at == 0 {
				if at = once(theirs[i+1]); at < 0 {
					t.Fatalf("%s has neither the line %q nor %q once, to put %q between", to, theirs[i-1], theirs[i+1], line)
				}
			}
			ours = slices.Insert(ours, at, line)
			copied++
		}
	}
	if err := os.WriteFile(to, []byte(strings.Join(ours, "\n")), 0o644); err != nil {
		t.Fatal(err)
	}
	return copied
}

func TestAnEditedProgramGetsBackWhatWasLeftOut(t *testing.T) {
	const program = "package main\n\nimport (\n\t\"fmt\"\n\t\"strings\"\n)\n\nfunc greeting(name string) string { return \"hello \" + strings.Repeat(name, 2) }\n\nfunc main() {\n\tname := new(string)\n\t*name = \"ab\"\n\tfmt.Println(greeting(*name))\n}\n"
	const printsOnly = "package main\n\nimport \"fmt\"\n\nfunc greeting(name string) string { return \"hello \" + name + name }\n\nfunc main() {\n\tname := new(string)\n\t*name = \"ab\"\n\tfmt.Println(greeting(*name))\n}\n"
	for _, test := range []struct {
		name, program, keep, added, leftOut, printed string
		crates                                       []string
		lines                                        map[string]int
	}{
		{"a function of a package it uses", program, "package main\n\nimport \"strings\"\n\nvar _ = strings.Fields\n",
			`strings::Fields(GoString::lit(" one two ")).len()`, "`Fields`", "goodbye abab 2\n", nil, nil},
		{"a package it didn't import", printsOnly, "package main\n\nimport \"bufio\"\n\nvar _ = bufio.ErrTooLong\n",
			`error::Error(&bufio::ErrTooLong().load())`, "`bufio`", "goodbye abab bufio.Scanner: token too long\n", []string{"go_bufio"}, map[string]int{"Cargo.toml": 1, "main.rs": 2}},
		{"Go's own fmt", program, "package main\n\nimport \"fmt\"\n\nvar _ = fmt.Errorf\n",
			`fmt::Errorf(GoString::lit("no %q"), args![GoString::lit("ab")])`, "`Errorf`", "goodbye abab no \"ab\"\n", []string{"go_fmt"}, map[string]int{"Cargo.toml": 1, "main.rs": 2}},
		{"a scan in a program that only printed", printsOnly, "package main\n\nimport \"fmt\"\n\nvar _ = fmt.Sscan\n",
			`{ let n = Ptr::new(0isize); fmt::Sscan(GoString::lit("42"), args![n]); n.load() }`, "`Sscan`", "goodbye abab 42\n", []string{"go_fmt"}, map[string]int{"Cargo.toml": 1, "main.rs": 2}},
		{"a map in a program without one", printsOnly, "package main\n\nvar _ = map[string]int{}\n",
			`gort::Map::from(vec![(GoString::lit("one"), 1isize)])`, "go_internal_runtime_maps", "goodbye abab map[one:1]\n", []string{"go_internal_runtime_maps"}, map[string]int{"Cargo.toml": 1, "main.rs": 1}},
	} {
		t.Run(test.name, func(t *testing.T) {
			outputs := t.TempDir()
			edited, again := filepath.Join(outputs, "edited"), filepath.Join(outputs, "again")
			files := map[string]string{"go.mod": "module greet\n\ngo 1.27\n", "main.go": test.program}
			for _, out := range []string{edited, again} {
				if _, err := printedBy(t, func() error {
					return runWhole(writeModule(t, files), out, savedForTests, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
				}); err != nil {
					t.Fatal(err)
				}
				files["keep.go"] = test.keep
			}
			t.Parallel()

			own := filepath.Join(edited, "main_go.rs")
			text, err := os.ReadFile(own)
			if err != nil {
				t.Fatal(err)
			}
			const greets, prints = `GoString::lit("hello ")`, `args![greeting(name.load())]`
			if !strings.Contains(string(text), greets) || !strings.Contains(string(text), prints) {
				t.Fatalf("the edits don't fit:\n%s", text)
			}
			changed := strings.NewReplacer(greets, `GoString::lit("goodbye ")`, prints, strings.TrimSuffix(prints, "]")+", "+test.added+"]").Replace(string(text))
			if err := os.WriteFile(own, []byte(changed), 0o644); err != nil {
				t.Fatal(err)
			}
			target := filepath.Join(outputs, "target")
			if said, err := builtAndRun(edited, target, "greet"); err == nil || !strings.Contains(said, test.leftOut) {
				t.Fatalf("without what was left out, the program gives %v and doesn't name %s:\n%s", err, test.leftOut, said)
			}

			for name, content := range readTree(t, filepath.Join(again, "vendor", "go")) {
				if err := writeBelow(edited, "vendor/go/"+name, []byte(content)); err != nil {
					t.Fatal(err)
				}
			}
			for name, want := range test.lines {
				if got := copyLinesNaming(t, test.crates, filepath.Join(again, name), filepath.Join(edited, name)); got != want {
					t.Errorf("%s takes %d more lines, and the README names %d", name, got, want)
				}
			}
			if slices.Contains(test.crates, "go_fmt") {
				for _, name := range []string{"main.rs", "main_go.rs"} {
					text, err := os.ReadFile(filepath.Join(edited, name))
					if err != nil {
						t.Fatal(err)
					}
					const small, whole = "use gort::fmt;\n", "use go_fmt as fmt;\n"
					if err := os.WriteFile(filepath.Join(edited, name), []byte(strings.Replace(strings.ReplaceAll(string(text), whole, ""), small, whole, 1)), 0o644); err != nil {
						t.Fatal(err)
					}
				}
			}
			if printed, err := builtAndRun(edited, target, "greet"); err != nil || printed != test.printed {
				t.Errorf("the program gives %v and prints:\n%s\nwant:\n%s", err, printed, test.printed)
			}
		})
	}
}

func builtAndRun(dir, target, name string) (string, error) {
	build := exec.Command("cargo", "build", "--quiet", "--target-dir", target)
	build.Dir = dir
	if said, err := build.CombinedOutput(); err != nil {
		return string(said), err
	}
	printed, err := exec.Command(filepath.Join(target, "debug", name)).CombinedOutput()
	return string(printed), err
}
