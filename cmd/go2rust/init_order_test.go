package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

func TestEachCommandStartsItsOwnPackagesInOrder(t *testing.T) {
	says := func(name string, imports ...string) string {
		text := "package " + name + "\n\n"
		for _, path := range imports {
			text += "import _ \"" + path + "\"\n"
		}
		return text + "\nfunc init() { println(\"" + name + "\") }\n"
	}
	command := func(imports ...string) string {
		text := "package main\n\n"
		for _, path := range imports {
			text += "import _ \"program/" + path + "\"\n"
		}
		return text + "\nfunc main() { println(\"main\") }\n"
	}
	src := writeModule(t, map[string]string{
		"go.mod":            "module program\n\ngo 1.27\n",
		"first/first.go":    says("first", "program/last"),
		"last/last.go":      says("last"),
		"middle/middle.go":  says("middle"),
		"cmd/both/main.go":  command("first", "middle"),
		"cmd/one/main.go":   command("middle"),
		"cmd/quiet/main.go": command(),
	})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, oneOfEach[:1], false, true) }); err != nil {
		t.Fatal(err)
	}
	for name, want := range map[string]string{
		"both":  "    go_program_last::init();\n    go_program_first::init();\n    go_program_middle::init();\n",
		"one":   "    go_program_middle::init();\n",
		"quiet": "",
	} {
		text, err := os.ReadFile(filepath.Join(out, "cmd", name, rules.StartPackagesFile))
		if want == "" {
			if !os.IsNotExist(err) {
				t.Errorf("a command that starts no package has %s: %v", rules.StartPackagesFile, err)
			}
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		if !strings.Contains(string(text), "start_packages() {\n"+want+"}") {
			t.Errorf("%s has\n%s\nnot\n%s", name, text, want)
		}
	}
}

func TestAStandardPackageIsNamedOnlyWhereItsPlaceShows(t *testing.T) {
	imports := map[string][]string{
		"crypto/sha256": {"crypto"},
		"errors":        nil,
		"crypto":        nil,
		"fmt":           {"errors", "os"},
		"os":            {"errors"},
		"zip":           {"os"},
		"program/asks":  {"crypto"},
		"program/says":  {"fmt", "program/asks"},
	}
	startedBy := func(path string) map[string]bool {
		started := map[string]bool{}
		var visit func(string)
		visit = func(path string) {
			started[path] = true
			for _, imported := range imports[path] {
				visit(imported)
			}
		}
		visit(path)
		return started
	}
	ours := func(path string) bool { return strings.HasPrefix(path, "program/") }
	order := []string{"crypto", "crypto/sha256", "errors", "os", "program/asks", "fmt", "program/says", "zip"}
	want := []string{"crypto/sha256", "os", "program/asks", "program/says", "zip"}
	if got := startedOnlyByName(order, ours, startedBy); !slices.Equal(got, want) {
		t.Errorf("named %v, want %v", got, want)
	}
}

func TestGoOrderIsTheOrderGoStartsPackagesIn(t *testing.T) {
	for _, dir := range []string{
		filepath.Join("testdata", "files_processes_http"),
		filepath.Join("..", "..", "tests", "XFAIL", "packages_start_in_go_s_order"),
	} {
		t.Run(filepath.Base(dir), func(t *testing.T) {
			t.Parallel()
			program := filepath.Join(t.TempDir(), "program.exe")
			build := exec.Command("go", "build", "-o", program, ".")
			build.Dir, build.Env = dir, append(os.Environ(), "CGO_ENABLED=0")
			if out, err := build.CombinedOutput(); err != nil {
				t.Fatalf("%v\n%s", err, out)
			}
			run := exec.Command(program)
			run.Dir, run.Env = t.TempDir(), append(os.Environ(), "GODEBUG=inittrace=1")
			var trace strings.Builder
			run.Stderr = &trace
			if err := run.Run(); err != nil {
				t.Fatal(err)
			}
			tr := &translator{srcDir: dir, target: runtime.GOOS + "/" + runtime.GOARCH}
			roots, err := load(packages.LoadAllSyntax|packages.NeedModule, dir, tr.target, tr.build, nil, nil, &tr.parsed)
			if err != nil {
				t.Fatal(err)
			}
			g, byPath := newInitGraph(roots[0])
			startedAlready := below(byPath["runtime"])
			withTask, err := tr.withInitTask(g, byPath)
			if err != nil {
				t.Fatal(err)
			}
			var started []string
			for line := range strings.Lines(trace.String()) {
				if fields := strings.Fields(line); len(fields) > 2 && fields[0] == "init" && fields[2][0] == '@' && !startedAlready[fields[1]] {
					started = append(started, fields[1]+"..inittask")
				}
			}
			var expected []string
			for _, path := range g.startOrder(withTask, startedAlready) {
				if task := initTask(path); slices.Contains(started, task) {
					expected = append(expected, task)
				}
			}
			if len(started) < 10 || !slices.Equal(started, expected) {
				t.Errorf("Go starts packages in the order\n%s\nnot\n%s", strings.Join(started, "\n"), strings.Join(expected, "\n"))
			}
		})
	}
}
