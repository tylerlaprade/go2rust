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

func copyLinesNaming(t *testing.T, name, from, to string) int {
	t.Helper()
	source, err := os.ReadFile(from)
	if err != nil {
		t.Fatal(err)
	}
	edited, err := os.ReadFile(to)
	if err != nil {
		t.Fatal(err)
	}
	theirs, ours := strings.Split(string(source), "\n"), strings.Split(string(edited), "\n")
	copied := 0
	for i, line := range theirs {
		if strings.Contains(line, name) {
			next := slices.Index(ours, theirs[i+1])
			if next < 0 || slices.Contains(ours[next+1:], theirs[i+1]) {
				t.Fatalf("%s doesn't have the line %q once, to put %q before", to, theirs[i+1], line)
			}
			ours = slices.Insert(ours, next, line)
			copied++
		}
	}
	if err := os.WriteFile(to, []byte(strings.Join(ours, "\n")), 0o644); err != nil {
		t.Fatal(err)
	}
	return copied
}

func TestAnEditedProgramGetsBackWhatWasLeftOut(t *testing.T) {
	const program = "package main\n\nimport (\n\t\"fmt\"\n\t\"strings\"\n)\n\nfunc greeting(name string) string { return \"hello \" + strings.Repeat(name, 2) }\n\nfunc main() { fmt.Println(greeting(\"ab\")) }\n"
	for _, test := range []struct {
		name, keep, added, leftOut, printed string
		crate                               string
		lines                               map[string]int
	}{
		{"a function of a package it uses", "package main\n\nimport \"strings\"\n\nvar _ = strings.Fields\n",
			`strings::Fields(GoString::lit(" one two ")).len()`, "`Fields`", "goodbye abab 2\n", "", nil},
		{"a package it didn't import", "package main\n\nimport \"bufio\"\n\nvar _ = bufio.ErrTooLong\n",
			`bufio::ErrTooLong().load()`, "`bufio`", "goodbye abab bufio.Scanner: token too long\n", "go_bufio", map[string]int{"Cargo.toml": 1, "main.rs": 2}},
	} {
		t.Run(test.name, func(t *testing.T) {
			outputs := t.TempDir()
			edited, again := filepath.Join(outputs, "edited"), filepath.Join(outputs, "again")
			files := map[string]string{"go.mod": "module greet\n\ngo 1.27\n", "main.go": program}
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
			const greets, prints = `GoString::lit("hello ")`, `args![greeting(GoString::lit("ab"))]`
			if !strings.Contains(string(text), greets) || !strings.Contains(string(text), prints) {
				t.Fatalf("the edits don't fit:\n%s", text)
			}
			changed := strings.NewReplacer(greets, `GoString::lit("goodbye ")`, prints, strings.TrimSuffix(prints, "]")+", "+test.added+"]").Replace(string(text))
			if err := os.WriteFile(own, []byte(changed), 0o644); err != nil {
				t.Fatal(err)
			}
			cargo := func(command string) (string, error) {
				run := exec.Command("cargo", command, "--quiet", "--target-dir", filepath.Join(outputs, "target"))
				run.Dir = edited
				printed, err := run.CombinedOutput()
				return string(printed), err
			}
			if said, err := cargo("check"); err == nil || !strings.Contains(said, test.leftOut) {
				t.Fatalf("without what was left out, cargo check gives %v and doesn't name %s:\n%s", err, test.leftOut, said)
			}

			for name, content := range readTree(t, filepath.Join(again, "vendor", "go")) {
				if err := writeBelow(edited, "vendor/go/"+name, []byte(content)); err != nil {
					t.Fatal(err)
				}
			}
			for name, want := range test.lines {
				if got := copyLinesNaming(t, test.crate, filepath.Join(again, name), filepath.Join(edited, name)); got != want {
					t.Errorf("%s takes %d more lines, and the README names %d", name, got, want)
				}
			}
			if printed, err := cargo("run"); err != nil || printed != test.printed {
				t.Errorf("cargo run gives %v and prints:\n%s\nwant:\n%s", err, printed, test.printed)
			}
		})
	}
}
