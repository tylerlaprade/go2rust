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
)

func TestGoOrderIsTheOrderGoStartsPackagesIn(t *testing.T) {
	for _, dir := range []string{
		filepath.Join("testdata", "files_processes_http"),
		filepath.Join("..", "..", "tests", "XFAIL", "packages_start_in_go_s_order"),
	} {
		t.Run(filepath.Base(dir), func(t *testing.T) {
			t.Parallel()
			program := filepath.Join(t.TempDir(), "program")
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
			roots, err := load(packages.LoadAllSyntax|packages.NeedModule, dir, tr.target, tr.build, nil, &tr.parsed)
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
