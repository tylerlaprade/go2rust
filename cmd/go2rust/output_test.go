package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io/fs"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
	"testing"

	"go2rust/rt"
)

var oneOfEach = []string{"darwin/arm64", "linux/amd64", "windows/amd64"}

func readTree(t *testing.T, dir string) map[string]string {
	t.Helper()
	files := map[string]string{}
	err := filepath.WalkDir(dir, func(file string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		content, err := os.ReadFile(file)
		below, _ := filepath.Rel(dir, file)
		files[filepath.ToSlash(below)] = string(content)
		return err
	})
	if err != nil {
		t.Fatal(err)
	}
	return files
}

func printedBy(t *testing.T, do func() error) (string, error) {
	t.Helper()
	file, err := os.Create(filepath.Join(t.TempDir(), "printed"))
	if err != nil {
		t.Fatal(err)
	}
	stdout, stderr := os.Stdout, os.Stderr
	os.Stdout, os.Stderr = file, file
	failure := do()
	os.Stdout, os.Stderr = stdout, stderr
	file.Close()
	text, err := os.ReadFile(file.Name())
	if err != nil {
		t.Fatal(err)
	}
	return string(text), failure
}

func writeModule(t *testing.T, files map[string]string) string {
	t.Helper()
	dir := t.TempDir()
	for name, text := range files {
		if err := writeBelow(dir, name, []byte(text)); err != nil {
			t.Fatal(err)
		}
	}
	return dir
}

func TestAWholeModuleIsWrittenByItsGoPaths(t *testing.T) {
	first, second := filepath.Join(t.TempDir(), "out"), filepath.Join(t.TempDir(), "elsewhere", "other")
	printed, err := printedBy(t, func() error { return runWhole("testdata/whole/app", first, savedForTests, oneOfEach, false) })
	if err != nil {
		t.Fatal(err)
	}
	files := readTree(t, first)
	for _, name := range []string{
		"app_go.rs", "cmd/serve/main.rs", "cmd/one/tool/main.rs", "cmd/two/tool/main.rs", "examples/demo/main.rs",
		"internal/a/b/c/d/e/f/f_go.rs", "vendor/example.com/next/next_go.rs", "vendor/example.com/next/LICENSE",
		"vendor/go/std/fmt/lib.rs", "vendor/go/std/LICENSE", "vendor/go/gort/src/lib.rs", ".cargo/config.toml", ".gitignore",
		"checks/checks_test_go.rs", "tests/go/main.rs", "tests/go/packages.rs", "tests/go/Cargo.toml",
	} {
		if _, ok := files[name]; !ok {
			t.Errorf("the output lacks %s", name)
		}
	}
	for name, text := range files {
		if strings.HasSuffix(name, "Cargo.toml") && regexp.MustCompile(`(path|build) = "([A-Za-z]:)?/`).MatchString(text) {
			t.Errorf("%s names a folder of this machine:\n%s", name, text)
		}
		if strings.Contains(text, filepath.Dir(first)) {
			t.Errorf("%s names the folder it was written in", name)
		}
	}
	for _, name := range []string{"one_tool", "two_tool"} {
		if !strings.Contains(files["cmd/"+strings.Replace(name, "_", "/", 1)+"/Cargo.toml"], `name = "`+name+`"`) {
			t.Errorf("no command is named %s", name)
		}
	}
	if !strings.Contains(files["cmd/only_linux/main.rs"], "Go does not build this command for this system") {
		t.Error("a command for Linux alone has no main elsewhere")
	}
	wantReport(t, printed, "Wrote 8 packages of example.com/app", "example.com/app/cmd/only_linux is only for linux/amd64", "example.com/app/winonly is only for windows/amd64", "example.com/next, which comes from the folder ../next",
		"example.com/app/tagged, whose build constraints leave out every file", "cargo build", "cargo test")

	if _, err := printedBy(t, func() error { return runWhole("testdata/whole/app", second, savedForTests, oneOfEach, false) }); err != nil {
		t.Fatal(err)
	}
	for name, text := range readTree(t, second) {
		if files[name] != text {
			t.Errorf("%s differs in a second output that uses the saved crates", name)
		}
		delete(files, name)
	}
	for name := range files {
		t.Errorf("a second output lacks %s", name)
	}
}

func TestAMovedOutputBuildsAlone(t *testing.T) {
	src, err := filepath.Abs("testdata/whole/app")
	if err != nil {
		t.Fatal(err)
	}
	saved, made := t.TempDir(), t.TempDir()
	if _, err := printedBy(t, func() error {
		return runWhole(src, filepath.Join(made, "out"), saved, everyTarget, false)
	}); err != nil {
		t.Fatal(err)
	}
	moved := filepath.Join(t.TempDir(), "moved")
	if err := os.Rename(filepath.Join(made, "out"), moved); err != nil {
		t.Fatal(err)
	}
	if err := os.RemoveAll(saved); err != nil {
		t.Fatal(err)
	}
	t.Parallel()
	goTool, err := exec.LookPath("go")
	if err != nil {
		t.Fatal(err)
	}
	build := exec.Command("cargo", "build", "--quiet", "--target-dir", "target")
	build.Dir = moved
	build.Env = append(os.Environ(), "GO2RUST_TEST_GO="+goTool, "GOTOOLCHAIN=", "PATH="+standInFor(t, "go"))
	built, err := build.CombinedOutput()
	if err != nil {
		t.Fatalf("cargo build: %v\n%s", err, built)
	}
	warnings := regexp.MustCompile(`(?m)^warning: .*\n.*`).FindAllString(string(built), -1)
	if len(warnings) != 1 || !regexp.MustCompile(`is never read\n +--> examples[/\\]demo[/\\]main_go\.rs:`).MatchString(warnings[0]) {
		t.Errorf("cargo build warns %q, want only of the unread assignment in examples/demo", warnings)
	}
	for name, pkg := range map[string]string{"serve": "./cmd/serve", "one_tool": "./cmd/one/tool", "two_tool": "./cmd/two/tool", "demo": "./examples/demo"} {
		native := exec.Command("go", "run", pkg)
		native.Dir = src
		want, err := native.CombinedOutput()
		if err != nil {
			t.Fatal(err)
		}
		program := exec.Command(filepath.Join(moved, "target", "debug", name))
		program.Env = append(os.Environ(), "GOROOT=")
		got, err := program.CombinedOutput()
		if err != nil || string(got) != string(want) {
			t.Errorf("%s printed %q (%v), Go %q", name, got, err, want)
		}
	}

	older := t.TempDir()
	for name, text := range map[string]string{"VERSION": "go1.24.0\n", "src/runtime/extern.go": "package runtime\n"} {
		if err := writeBelow(older, name, []byte(text)); err != nil {
			t.Fatal(err)
		}
	}
	root, err := exec.Command("go", "env", "GOROOT").Output()
	if err != nil {
		t.Fatal(err)
	}
	version, err := goOutput(src, "env", "GOVERSION")
	if err != nil {
		t.Fatal(err)
	}
	check := func(recorded, wantRoot string, env ...string) {
		t.Helper()
		if err := writeBelow(moved, libraryDir+"/gort/go-version", []byte(recorded+"\n")); err != nil {
			t.Fatal(err)
		}
		checked := exec.Command("cargo", "check", "--quiet", "--target-dir", "target", "-p", "gort", "--message-format=json-render-diagnostics")
		checked.Dir, checked.Env = moved, append(slices.Clone(build.Env), env...)
		var failures strings.Builder
		checked.Stderr = &failures
		out, err := checked.Output()
		if err != nil {
			t.Fatalf("cargo check of the runtime for %s with %v: %v\n%s", recorded, env, err, failures.String())
		}
		for line := range strings.Lines(string(out)) {
			var ran struct{ Env [][2]string }
			if err := json.Unmarshal([]byte(line), &ran); err != nil {
				t.Fatal(err)
			}
			if slices.Contains(ran.Env, [2]string{"GO2RUST_GOVERSION", recorded}) && slices.Contains(ran.Env, [2]string{"GO2RUST_GOROOT", wantRoot}) {
				return
			}
		}
		t.Errorf("for %s with %v, the runtime is not built as that version with GOROOT %q:\n%s", recorded, env, wantRoot, out)
	}
	check(version, "", "GO2RUST_TEST_ONLY_GO="+older, "GOROOT="+older)
	for _, experiment := range []string{"-X:nodwarf5", " X:nodwarf5"} {
		check(version+experiment, strings.TrimSpace(string(root)))
	}
}

func TestFoldersNamedAlike(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module program\n\ngo 1.27\n",
		"main.go": `package main

import (
	"runtime"
	"strings"

	a "program/a/util"
	b "program/b/util"
)

func crash(index func([]int, int) int) {
	defer func() {
		println(recover().(error).Error())
		pcs := make([]uintptr, 20)
		frames := runtime.CallersFrames(pcs[:runtime.Callers(0, pcs)])
		for {
			frame, more := frames.Next()
			if strings.HasPrefix(frame.Function, "program/") || strings.HasPrefix(frame.Function, "main.") {
				println(frame.Function, frame.File[strings.LastIndex(frame.File, "/")+1:], frame.Line)
			}
			if !more {
				return
			}
		}
	}()
	index([]int{1, 2, 3}, 3)
}

func main() {
	println(a.Where())
	println(b.Where())
	crash(a.Index)
	crash(b.Index)
}
`,
		"a/util/util.go": `package util

import "runtime"

type pair struct{ first, second int }

func (p pair) sum() int {
	return p.first + p.second
}

func Where() (string, int) {
	pc, _, line, _ := runtime.Caller(0)
	return runtime.FuncForPC(pc).Name(), line
}

func Index(s []int, i int) int {
	i += pair{0, 0}.sum()
	return s[i]
}
`,
		"b/util/util.go": `package util

import "runtime"

func Index(s []int, i int) int {
	return s[i]
}

func Where() (string, int) {
	pc, _, line, _ := runtime.Caller(0)
	return runtime.FuncForPC(pc).Name(), line
}
`,
	})
	_, want, exit := printedAndExit(t, src, "go", "run", ".")
	if exit != 0 {
		t.Fatal(want)
	}
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error {
		return runWhole(src, out, savedForTests, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(err)
	}
	t.Parallel()
	run := func(folder string, options ...string) (built, printed string) {
		_, built, exit := printedAndExit(t, out, "cargo", append([]string{"build", "--quiet", "--target-dir", "target"}, options...)...)
		if exit != 0 {
			t.Fatalf("cargo build with %v:\n%s", options, built)
		}
		_, printed, exit = printedAndExit(t, out, filepath.Join(out, "target", folder, "program"))
		if exit != 0 {
			t.Errorf("built with %v, it exits %d", options, exit)
		}
		return built, printed
	}
	type cut struct {
		folder  string
		options []string
	}
	cuts := []cut{{"debug", []string{"--config", `profile.dev.trim-paths="all"`}}}
	if runtime.GOOS != "windows" {
		cuts = append(cuts, cut{"release", []string{"--release", "--config", `profile.release.trim-paths="object"`}})
	}
	for _, c := range cuts {
		if _, got := run(c.folder, c.options...); got != want {
			t.Errorf("built with %v, it printed\n%s\nGo\n%s", c.options, got, want)
		}
	}
	rewritten := fmt.Sprintf("target.'cfg(all())'.rustflags=[%q]", "--remap-path-prefix="+out+"=/src")
	built, printed := run("debug", "--config", rewritten)
	if said := strings.Count(built+printed, "Go lines are left out: this program was built with the compiler flag --remap-path-prefix"); said != 1 {
		t.Errorf("built with rewritten paths, it said %d times that it has no Go lines\n%s%s", said, built, printed)
	}
}

func TestAnOutputKeepsWhatSomeoneChanged(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":           "module program\n\ngo 1.27\n",
		"main.go":          "package main\n\nimport \"program/words\"\n\nfunc main() { println(words.Hello) }\n",
		"words/words.go":   "package words\n\nconst Hello = \"hello\"\n",
		"unused/unused.go": "package unused\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	translate := func(force bool) error {
		_, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, []string{"linux/amd64"}, force) })
		return err
	}
	if err := translate(false); err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"Cargo.lock", "target/debug/program", ".git/config"} {
		if err := writeBelow(out, name, []byte("x")); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.RemoveAll(filepath.Join(src, "unused")); err != nil {
		t.Fatal(err)
	}
	if err := translate(false); err != nil {
		t.Fatalf("an untouched output is refused: %v", err)
	}
	if _, err := os.Stat(filepath.Join(out, "unused")); err == nil {
		t.Error("the crate of a package that is gone stays")
	}
	refused := func(name, why string) {
		t.Helper()
		before := readTree(t, out)
		err := translate(false)
		if err == nil || !strings.Contains(err.Error(), name) || !strings.Contains(err.Error(), why) || !strings.Contains(err.Error(), "-force") {
			t.Errorf("the error is %v", err)
		}
		after := readTree(t, out)
		if len(after) != len(before) || after[name] != before[name] {
			t.Error("a refused run changed the output")
		}
	}
	if err := os.WriteFile(filepath.Join(out, "words/words_go.rs"), []byte("mine"), 0o644); err != nil {
		t.Fatal(err)
	}
	refused("words/words_go.rs", "changes made since")
	if err := translate(true); err != nil {
		t.Fatal(err)
	}
	if text := readTree(t, out)["words/words_go.rs"]; text == "mine" {
		t.Error("-force leaves an edit")
	}
	if err := os.Remove(filepath.Join(out, "main_go.rs")); err != nil {
		t.Fatal(err)
	}
	refused("main_go.rs", "files removed since")
	if err := translate(true); err != nil {
		t.Fatal(err)
	}
	if err := writeBelow(out, "notes.txt", []byte("mine")); err != nil {
		t.Fatal(err)
	}
	refused("notes.txt", "did not write")
	if err := translate(true); err != nil {
		t.Fatal(err)
	}
	if readTree(t, out)["notes.txt"] != "mine" {
		t.Error("-force removes someone's file")
	}
	entries, err := os.ReadDir(filepath.Dir(out))
	if err != nil || len(entries) != 1 {
		t.Errorf("the runs leave %v beside the output", entries)
	}
}

func TestAnOutputInsideAModuleIsNoPartOfIt(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":              "module program\n\ngo 1.27\n",
		"main.go":             "package main\n\nimport \"embed\"\n\n//go:embed data\nvar files embed.FS\n\nfunc main() {}\n",
		"data/sub/sub.go":     "package sub\n",
		"data/sub/words.txt":  "words\n",
		"command/command.go":  "package main\n\nfunc main() {}\n",
		"command/command.txt": "words\n",
	})
	listed := func() string {
		t.Helper()
		packages, err := goOutput(src, "list", "./...")
		if err != nil {
			t.Fatal(err)
		}
		return packages
	}
	before := listed()
	for range 2 {
		printed, err := printedBy(t, func() error {
			return runWhole(src, filepath.Join(src, "rust"), savedForTests, oneOfEach[:1], false)
		})
		if err != nil {
			t.Fatal(err)
		}
		wantReport(t, printed, "Wrote 3 packages of program")
		if strings.Contains(printed, "not translated") {
			t.Errorf("the output is taken for the module's: %s", printed)
		}
		if after := listed(); after != before {
			t.Errorf("Go lists\n%s\nafter the translation and\n%s\nbefore it", after, before)
		}
	}
	for _, folder := range []string{".", "command"} {
		files := readTree(t, src)
		_, err := printedBy(t, func() error {
			return runWhole(src, filepath.Join(src, folder), savedForTests, oneOfEach[:1], true)
		})
		if err == nil || !strings.Contains(err.Error(), "holds the Go package") {
			t.Errorf("-force into %s gives %v", folder, err)
		}
		if after := readTree(t, src); !maps.Equal(files, after) {
			t.Errorf("a refused translation into %s changed the module", folder)
		}
	}
}

func TestAnOutputThatStopsAPackageFromBuildingIsRefused(t *testing.T) {
	embeds := func(pkg, pattern string) string {
		return "package " + pkg + "\n\nimport \"embed\"\n\n//go:embed " + pattern + "\nvar files embed.FS\n"
	}
	for _, c := range []struct {
		pattern, out string
		refused      bool
	}{
		{"*", "rust", true},
		{"rust/words.txt", "rust", true},
		{"*", "gen/rust", true},
		{"data/*", "data/gen/rust", true},
		{"data", "data/rust", false},
		{"all:data", "data/rust", false},
	} {
		for _, file := range []string{"main.go", "main_test.go", "other/other.go", "main_windows.go"} {
			if file != "main.go" && c.out != "gen/rust" {
				continue
			}
			dir, name := filepath.Split(filepath.FromSlash(file))
			files := map[string]string{
				"go.mod":               "module program\n\ngo 1.27\n",
				"main.go":              "package main\n\nfunc main() {}\n",
				"rust/words.txt":       "words\n",
				dir + "data/words.txt": "words\n",
			}
			pkg := "main"
			if dir != "" {
				pkg = "other"
			}
			files[file] = embeds(pkg, c.pattern)
			if name == "main.go" {
				files[file] += "\nfunc main() {}\n"
			}
			src := writeModule(t, files)
			before := readTree(t, src)
			_, err := printedBy(t, func() error {
				return runWhole(src, filepath.Join(src, dir, filepath.FromSlash(c.out)), savedForTests, []string{"darwin/arm64"}, true)
			})
			after := readTree(t, src)
			if c.refused {
				if err == nil || !strings.Contains(err.Error(), "name another output folder") {
					t.Errorf("%s: a translation into %s with //go:embed %s gives %v", file, c.out, c.pattern, err)
				}
				if !maps.Equal(after, before) {
					t.Errorf("%s: a refused translation into %s changed the module", file, c.out)
				}
				if _, err := os.Stat(filepath.Join(src, dir, "gen")); err == nil {
					t.Errorf("%s: a refused translation left a folder", file)
				}
				continue
			}
			if err != nil {
				t.Errorf("%s: a translation into %s with //go:embed %s is refused: %v", file, c.out, c.pattern, err)
				continue
			}
			if text, err := goOutput(src, "vet", "./..."); err != nil {
				t.Errorf("Go refuses the package after a translation into %s: %v %s", c.out, err, text)
			}
			for name := range after {
				if strings.Contains(name, "embed/data/rust") || strings.Contains(name, "embed/data/.go2rust") {
					t.Errorf("the translation holds itself: %s", name)
				}
			}
		}
	}
}

func TestAnEmbeddedFolderLeavesOutOtherModules(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":               "module program\n\ngo 1.27\n",
		"main.go":              "package main\n\nimport \"embed\"\n\n//go:embed all:data\nvar files embed.FS\n\nfunc main() {}\n",
		"data/words.txt":       "words\n",
		"data/.words.txt":      "words\n",
		"data/inner/go.mod":    "module inner\n",
		"data/inner/words.txt": "words\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, oneOfEach[:1], false) }); err != nil {
		t.Fatal(err)
	}
	var embedded []string
	for name := range readTree(t, out) {
		if below, ok := strings.CutPrefix(name, "embed/"); ok {
			embedded = append(embedded, below)
		}
	}
	slices.Sort(embedded)
	if want := []string{"data/.words.txt", "data/words.txt"}; !slices.Equal(embedded, want) {
		t.Errorf("the crate embeds %q, Go %q", embedded, want)
	}
}

func TestAPackageOfAnotherSystemIsNotHidden(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":             "module program\n\ngo 1.27\n",
		"main.go":            "package main\n\nfunc main() {}\n",
		"win/win_windows.go": "package win\n",
	})
	_, err := printedBy(t, func() error {
		return runWhole(src, filepath.Join(src, "win"), savedForTests, []string{"darwin/arm64"}, true)
	})
	if err == nil || !strings.Contains(err.Error(), "holds the Go package program/win") {
		t.Errorf("a translation for a Mac into a package for Windows gives %v", err)
	}
}

func TestAProgramGoDoesNotEmbedForIsRefused(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":  "module program\n\ngo 1.27\n",
		"main.go": "package main\n\nimport \"embed\"\n\n//go:embed missing\nvar files embed.FS\n\nfunc main() {}\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	_, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, oneOfEach[:1], false) })
	if err == nil {
		t.Error("a program with nothing to embed is translated")
	}
	if _, err := os.Stat(out); err == nil {
		t.Error("a refused program leaves an output")
	}
}

func TestAnotherGoModuleIsNotOverwritten(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":       "module program\n\ngo 1.27\n",
		"main.go":      "package main\n\nfunc main() {}\n",
		"inner/go.mod": "module inner\n",
	})
	_, err := printedBy(t, func() error {
		return runWhole(src, filepath.Join(src, "inner"), savedForTests, oneOfEach[:1], true)
	})
	if err == nil || !strings.Contains(err.Error(), "is a Go module") {
		t.Errorf("-force into another module gives %v", err)
	}
}

func TestCommandsNamedLikeOtherCratesAreRenamed(t *testing.T) {
	files := map[string]string{"go.mod": "module program\n\ngo 1.27\n"}
	folders := []string{"gort", "go_gort", "gort-lines", "gort_positions", "go_errors", "build", "go_build"}
	for _, folder := range folders {
		files["cmd/"+folder+"/main.go"] = "package main\n\nimport \"errors\"\n\nfunc main() { println(errors.New(\"" + folder + "\").Error()) }\n"
	}
	src, out := writeModule(t, files), filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, nil, false) }); err != nil {
		t.Fatal(err)
	}
	metadata := exec.Command("cargo", "metadata", "--format-version", "1")
	metadata.Dir = out
	var problems strings.Builder
	metadata.Stderr = &problems
	text, err := metadata.Output()
	if err != nil {
		t.Fatalf("cargo metadata: %v\n%s", err, problems.String())
	}
	var workspace struct {
		Packages []struct {
			ManifestPath string `json:"manifest_path"`
			Targets      []struct {
				Name string
				Kind []string
			}
		}
	}
	if err := json.Unmarshal(text, &workspace); err != nil {
		t.Fatal(err)
	}
	got := map[string]string{}
	for _, p := range workspace.Packages {
		for _, target := range p.Targets {
			if slices.Contains(target.Kind, "bin") {
				got[filepath.Base(filepath.Dir(p.ManifestPath))] = target.Name
			}
		}
	}
	want := map[string]string{
		"gort": "go_go_gort", "go_gort": "go_gort", "gort-lines": "go_gort_lines", "gort_positions": "go_gort_positions",
		"go_errors": "go_go_errors", "build": "go_go_build", "go_build": "go_build",
	}
	if !maps.Equal(got, want) {
		t.Errorf("the commands are %v, not %v", got, want)
	}
}

func TestCommandsOfOneSpellingHaveNamesOfTheirOwn(t *testing.T) {
	long := strings.Repeat("long", 30)
	commands := map[string]bool{
		"example.com/x/a-b": true, "example.com/x/a_b": true, "example.com/x/a.b": true, "example.com/tool": true, "example.com/tool/v2": true,
		"example.com/one/" + long: true, "example.com/two/" + long: true, "example.com/x/235": true, "example.com/library": false,
	}
	names := func() map[string]string {
		tree := &outputTree{names: map[string]string{}}
		tree.nameCommands(commands)
		return tree.names
	}
	got := names()
	taken := map[string]bool{}
	for command, wanted := range commands {
		name := got[command]
		if wanted != (name != "") || taken[name] || len(name) > longestProgramName+len("go_") {
			t.Errorf("the commands are %v", got)
			break
		}
		taken[name] = wanted
	}
	if got["example.com/x/235"] != "go_235" {
		t.Errorf("example.com/x/235 is %s", got["example.com/x/235"])
	}
	for range 20 {
		if again := names(); !maps.Equal(got, again) {
			t.Fatalf("the commands are %v, and then %v", got, again)
		}
	}
}

func TestAnOutputDoesNotDependOnWhatWasSaved(t *testing.T) {
	unix := writeModule(t, map[string]string{
		"go.mod":  "module program\n\ngo 1.27\n",
		"main.go": "package main\n\nimport (\n\t\"path/filepath\"\n\t\"syscall\"\n)\n\nfunc main() { println(filepath.Base(\"a/b\"), syscall.Kill(0, 0) == nil) }\n",
	})
	everywhere := writeModule(t, map[string]string{
		"go.mod":  "module other\n\ngo 1.27\n",
		"main.go": "package main\n\nimport \"path/filepath\"\n\nfunc main() { println(filepath.Base(\"a/b\")) }\n",
	})
	saved := t.TempDir()
	translate := func(src string) map[string]string {
		t.Helper()
		out := filepath.Join(t.TempDir(), "out")
		if _, err := printedBy(t, func() error { return runWhole(src, out, saved, nil, false) }); err != nil {
			t.Fatal(err)
		}
		return readTree(t, out)
	}
	first := translate(unix)
	translate(everywhere)
	second := translate(unix)
	for name, text := range second {
		if first[name] != text {
			t.Errorf("%s differs once another program's crates are saved", name)
		}
	}
	if len(first) != len(second) {
		t.Errorf("%d files at first, %d once another program's crates are saved", len(first), len(second))
	}
}

func TestAnUnfinishedOutputIsFinished(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":  "module program\n\ngo 1.27\n",
		"main.go": "package main\n\nfunc main() { println(1) }\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	translate := func() error {
		_, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, oneOfEach[:1], false) })
		return err
	}
	if err := translate(); err != nil {
		t.Fatal(err)
	}
	want := readTree(t, out)
	index := filepath.Join(out, filesIndex)
	if err := os.WriteFile(index, []byte(unfinished+"\n"+want[filesIndex]), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.RemoveAll(filepath.Join(out, "vendor")); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(out, "main_go.rs"), []byte("mine"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := translate(); err == nil || !strings.Contains(err.Error(), "changes made since: main_go.rs\n") {
		t.Errorf("an edit in an unfinished output gives %v", err)
	}
	if err := os.WriteFile(filepath.Join(out, "main_go.rs"), []byte(want["main_go.rs"]), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := translate(); err != nil {
		t.Fatal(err)
	}
	if !maps.Equal(readTree(t, out), want) {
		t.Error("the finished output differs from one written at once")
	}
}

func TestAnOutputIsWrittenThroughNoLink(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":         "module program\n\ngo 1.27\n",
		"main.go":        "package main\n\nimport \"program/words\"\n\nfunc main() { println(words.Hello) }\n",
		"words/words.go": "package words\n\nconst Hello = \"hello\"\n",
	})
	real, elsewhere := t.TempDir(), t.TempDir()
	out := filepath.Join(t.TempDir(), "link")
	if err := os.Symlink(real, out); err != nil {
		t.Skip(err)
	}
	translate := func(force bool) error {
		_, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, oneOfEach[:1], force) })
		return err
	}
	for range 2 {
		if err := translate(false); err != nil {
			t.Fatalf("an output named by a link is refused: %v", err)
		}
	}
	if _, ok := readTree(t, real)["main_go.rs"]; !ok {
		t.Error("the folder the link names has no output")
	}
	mine := filepath.Join(elsewhere, "mine.rs")
	if err := os.WriteFile(mine, []byte("mine"), 0o644); err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"main_go.rs", "words"} {
		if err := os.RemoveAll(filepath.Join(real, name)); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.Symlink(mine, filepath.Join(real, "main_go.rs")); err != nil {
		t.Fatal(err)
	}
	if err := translate(true); err != nil {
		t.Fatal(err)
	}
	if err := os.RemoveAll(filepath.Join(real, "words")); err != nil {
		t.Fatal(err)
	}
	if err := os.Symlink(elsewhere, filepath.Join(real, "words")); err != nil {
		t.Fatal(err)
	}
	if err := translate(true); err == nil || !strings.Contains(err.Error(), "is a link") {
		t.Errorf("-force into a linked folder gives %v", err)
	}
	if files := readTree(t, elsewhere); len(files) != 1 || files["mine.rs"] != "mine" {
		t.Errorf("-force wrote outside the output: %v", files)
	}
}

func TestSavedCratesNameNoCheckout(t *testing.T) {
	saved := t.TempDir()
	if _, err := printedBy(t, func() error {
		return runWhole("testdata/reuse/one", filepath.Join(t.TempDir(), "out"), saved, []string{"linux/amd64"}, false)
	}); err != nil {
		t.Fatal(err)
	}
	repository, err := filepath.Abs("../..")
	if err != nil {
		t.Fatal(err)
	}
	files := readTree(t, saved)
	if len(files) == 0 {
		t.Fatal("no crate was saved")
	}
	for name, text := range files {
		if strings.HasSuffix(name, "Cargo.toml") && strings.Contains(text, filepath.ToSlash(repository)) {
			t.Errorf("%s names this checkout", name)
		}
	}
}

func TestWhatCannotBeTranslatedIsNamed(t *testing.T) {
	const goMod = "module program\n\ngo 1.27\n"
	const command = "package main\n\nfunc main() {}\n"
	for _, c := range []struct {
		what, folder string
		files        map[string]string
		want         string
	}{
		{"a file", "main.go", map[string]string{"go.mod": goMod, "main.go": command}, "is a file"},
		{"no module", ".", map[string]string{"main.go": command}, "go mod init"},
		{"a workspace's own folder", ".", map[string]string{"go.work": "go 1.27\n\nuse ./program\n", "program/go.mod": goMod, "program/main.go": command}, "in none of its modules"},
		{"a package at target", ".", map[string]string{"go.mod": goMod, "target/target.go": "package target\n"}, "program/target"},
		{"a package at tests/go", ".", map[string]string{"go.mod": goMod, "tests/go/x.go": "package x\n"}, "program/tests/go"},
		{"no package", ".", map[string]string{"go.mod": goMod}, "no packages"},
	} {
		t.Run(c.what, func(t *testing.T) {
			out := filepath.Join(t.TempDir(), "out")
			_, err := printedBy(t, func() error {
				return runWhole(filepath.Join(writeModule(t, c.files), c.folder), out, savedForTests, []string{"linux/amd64"}, false)
			})
			if err == nil || !strings.Contains(err.Error(), c.want) {
				t.Errorf("the error is %v, want %q", err, c.want)
			}
			if _, err := os.Stat(out); err == nil {
				t.Error("a refused translation leaves an output folder")
			}
		})
	}
}

func TestAWorkspaceTranslatesOneOfItsModules(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.work":     "go 1.27\n\nuse (\n\t./app\n\t./near\n)\n",
		"app/go.mod":  "module example.com/app\n\ngo 1.27\n",
		"app/main.go": "package main\n\nimport \"example.com/near\"\n\nfunc main() { near.F() }\n",
		"near/go.mod": "module example.com/near\n\ngo 1.27\n",
		"near/f.go":   "package near\n\nfunc F() {}\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	printed, err := printedBy(t, func() error {
		return runWhole(filepath.Join(src, "app"), out, savedForTests, []string{"linux/amd64"}, false)
	})
	if err != nil {
		t.Fatal(err)
	}
	wantReport(t, printed, "Wrote 1 package of example.com/app", "example.com/near, which comes from the folder", "cargo run")
	if _, ok := readTree(t, out)["vendor/example.com/near/f_go.rs"]; !ok {
		t.Error("the other module's package is missing")
	}
}

func TestTheRuntimeIsEmbeddedWhole(t *testing.T) {
	tracked, err := exec.Command("git", "ls-files", "../../rt").Output()
	if err != nil {
		t.Skip("not a git checkout")
	}
	leftOut := []string{"embed.go", "Cargo.lock", "lines/Cargo.lock", "positions/Cargo.lock"}
	for name := range strings.FieldsSeq(string(tracked)) {
		name = strings.TrimPrefix(name, "../../rt/")
		if slices.Contains(leftOut, name) || strings.HasPrefix(name, "tests/") {
			continue
		}
		if _, err := rt.Source.ReadFile(name); err != nil {
			t.Errorf("rt/%s is not in the command: name it in rt/embed.go or here", name)
		}
	}
}

func TestAnOutputHasOneSetOfCompilerFlags(t *testing.T) {
	src := writeModule(t, map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": "package main\n\nfunc main() { println(1) }\n"})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, []string{"windows/amd64"}, false) }); err != nil {
		t.Fatal(err)
	}
	files := readTree(t, out)
	if !strings.Contains(files[".cargo/config.toml"], "+crt-static") {
		t.Error("the output's compiler flags lack the runtime's own")
	}
	for name := range files {
		if strings.HasSuffix(name, "/.cargo/config.toml") {
			t.Errorf("%s is a second set of compiler flags, which cargo does not read from the output's folder", name)
		}
	}
}

func TestAWindowsBuildSaysHowToInstallTheCollector(t *testing.T) {
	if runtime.GOOS != "windows" {
		t.Skip("other systems build the collector without vcpkg")
	}
	src := writeModule(t, map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": "package main\n\nfunc main() { println(1) }\n"})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error {
		return runWhole(src, out, savedForTests, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(err)
	}
	shipped, err := os.Stat(filepath.Join(out, "vendor", "go", "gort", "triplets"))
	if err != nil {
		t.Fatal(err)
	}
	command := regexp.MustCompile(`\\vcpkg\.exe install "--overlay-triplets=([^"]+)" bdwgc:(\S+)`)
	t.Setenv("VCPKG_ROOT", t.TempDir())
	for _, with := range []string{"a vcpkg without the collector", "no VCPKG_ROOT"} {
		if with == "no VCPKG_ROOT" {
			os.Unsetenv("VCPKG_ROOT")
		}
		_, failures, exit := printedAndExit(t, out, "cargo", "build", "--target-dir", "target")
		said := command.FindStringSubmatch(failures)
		if exit == 0 || said == nil {
			t.Fatalf("with %s, cargo build exits %d without the command that installs it:\n%s", with, exit, failures)
		}
		if named, err := os.Stat(said[1]); err != nil || !os.SameFile(named, shipped) {
			t.Errorf("with %s, it names %s, not the output's triplets: %v", with, said[1], err)
		}
		if _, err := os.Stat(filepath.Join(said[1], said[2]+".cmake")); err != nil {
			t.Errorf("with %s: %v", with, err)
		}
	}
}

func TestTheRuntimesOwnTestsStayInTheRepository(t *testing.T) {
	dir := t.TempDir()
	if err := copyRuntime(dir); err != nil {
		t.Fatal(err)
	}
	copied := readTree(t, dir)
	for name := range copied {
		if strings.HasPrefix(name, "tests/") {
			t.Errorf("a translation holds rt/%s", name)
		}
	}
	manifest, err := os.ReadFile("../../rt/Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	for _, table := range []string{"[[test]]", "dev-dependencies]"} {
		if !strings.Contains(string(manifest), table) {
			t.Errorf("rt/Cargo.toml has no %s, so this test checks nothing", table)
		}
		if strings.Contains(copied["Cargo.toml"], table) {
			t.Errorf("a translation's runtime has %s in its Cargo.toml", table)
		}
	}
	for _, table := range []string{"[lib]", "[dependencies]", "[target.'cfg(unix)'.dependencies]", "[target.'cfg(windows)'.dependencies]"} {
		if !strings.Contains(copied["Cargo.toml"], table) {
			t.Errorf("a translation's runtime lost %s from its Cargo.toml", table)
		}
	}
}

func printedAndExit(t *testing.T, dir, name string, args ...string) (stdout string, stderr string, exit int) {
	t.Helper()
	cmd := exec.Command(name, args...)
	cmd.Dir = dir
	var out, failures bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &failures
	err := cmd.Run()
	if _, ended := errors.AsType[*exec.ExitError](err); err != nil && !ended {
		t.Fatal(err)
	}
	return out.String(), failures.String(), cmd.ProcessState.ExitCode()
}

func runWhole(srcDir, outDir, savedDir string, named []string, force bool) error {
	if savedDir == "" {
		savedDir = savedForTests
	}
	return writeProgram(srcDir, outDir, &savedCrates{dir: savedDir}, named, force)
}
