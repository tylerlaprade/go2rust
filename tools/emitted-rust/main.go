package main

import (
	"bytes"
	"errors"
	"flag"
	"fmt"
	"io/fs"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"

	"go2rust/rules"
	"go2rust/tools/internal/host"
)

const programs = "cmd/go2rust-rules/testdata/readable"

func main() {
	update := flag.Bool("update", false, "write the Rust the translator emits now over the committed Rust")
	build := flag.Bool("run", false, "also build each program's Rust, run it and compare its output with expected_output.txt")
	jobs := flag.Int("jobs", runtime.NumCPU(), "cargo jobs")
	work := flag.String("work", filepath.Join(os.TempDir(), "go2rust-emitted-rust"), "where translations and builds are kept")
	flag.Parse()

	problems, err := check(*work, *update, *build, *jobs)
	if err != nil {
		fmt.Fprintln(os.Stderr, "emitted-rust:", err)
		os.Exit(1)
	}
	for _, problem := range problems {
		fmt.Println(problem)
	}
	if len(problems) > 0 {
		os.Exit(1)
	}
}

func check(work string, update, build bool, jobs int) ([]string, error) {
	root, err := exec.Command("git", "rev-parse", "--show-toplevel").Output()
	if err != nil {
		return nil, fmt.Errorf("find the repository: %w", err)
	}
	if err := os.Chdir(strings.TrimSpace(string(root))); err != nil {
		return nil, err
	}
	work, err = filepath.Abs(work)
	if err != nil {
		return nil, err
	}
	translator := filepath.Join(work, host.Executable("go2rust-rules"))
	if err := command("", "go", "build", "-o", translator, "./cmd/go2rust-rules"); err != nil {
		return nil, err
	}
	entries, err := os.ReadDir(programs)
	if err != nil {
		return nil, err
	}
	var problems []string
	allRust, allGo := 0, 0
	for _, entry := range entries {
		p := program{
			name:   entry.Name(),
			source: filepath.Join(programs, entry.Name()),
			out:    filepath.Join(work, "out", entry.Name()),
			cache:  filepath.Join(work, "stdlib"),
		}
		if err := os.RemoveAll(p.out); err != nil {
			return nil, err
		}
		if err := command("", translator, "-runtime", "rt", "-cache", p.cache, p.source, p.out); err != nil {
			return nil, err
		}
		emitted, err := p.emitted()
		if err != nil {
			return nil, err
		}
		goLines, err := p.goLines()
		if err != nil {
			return nil, err
		}
		rustLines := 0
		for _, text := range emitted {
			rustLines += codeLines(text)
		}
		fmt.Printf("%-16s %4d lines of Go, %4d of Rust, %.2f for one\n", p.name, goLines, rustLines, float64(rustLines)/float64(goLines))
		allRust += rustLines
		allGo += goLines
		problems = append(problems, prefixed(p.name, overLimits(emitted, goLines))...)

		committed := filepath.Join(p.source, "rust")
		if update {
			if err := replace(committed, emitted); err != nil {
				return nil, err
			}
		}
		saved, err := readRust(committed)
		if err != nil {
			return nil, err
		}
		problems = append(problems, prefixed(p.name, compare(saved, emitted))...)
		if build {
			err := p.run(filepath.Join(work, "target"), jobs)
			reason, known := failing[p.name]
			switch {
			case err != nil && known:
				fmt.Printf("%s still fails: %s\n", p.name, reason)
			case err != nil:
				problems = append(problems, p.name+": "+err.Error())
			case known:
				problems = append(problems, p.name+": its Rust runs now; take it out of failing in tools/emitted-rust/limits.go")
			}
		}
	}
	return append(problems, prefixed("all programs", overLength(allRust, allGo, mostRustForOneGoLineAltogether))...), nil
}

func command(dir, name string, args ...string) error {
	cmd := exec.Command(name, args...)
	cmd.Dir = dir
	if out, err := cmd.CombinedOutput(); err != nil {
		return fmt.Errorf("%s: %w\n%s", strings.Join(cmd.Args, " "), err, out)
	}
	return nil
}

func prefixed(name string, problems []string) []string {
	for i := range problems {
		problems[i] = name + ": " + problems[i]
	}
	return problems
}

type program struct {
	name, source, out, cache string
}

func (p program) emitted() (map[string]string, error) {
	files, err := readRust(p.out)
	if err != nil {
		return nil, err
	}
	list := exec.Command("go", "list", "-f", "{{if ne .Name \"main\"}}{{.Module.Path}} {{.ImportPath}}{{end}}", "./...")
	list.Dir = p.source
	out, err := list.Output()
	if err != nil {
		return nil, fmt.Errorf("go list in %s: %w", p.source, err)
	}
	for line := range strings.Lines(string(out)) {
		module, path, ok := strings.Cut(strings.TrimSpace(line), " ")
		if !ok {
			continue
		}
		crate, err := readRust(filepath.Join(p.cache, "go", rules.CrateName(path)))
		if err != nil {
			return nil, err
		}
		for name, text := range crate {
			files[filepath.Join(strings.TrimPrefix(path, module+"/"), name)] = text
		}
	}
	return files, nil
}

func (p program) goLines() (int, error) {
	total := 0
	err := filepath.WalkDir(p.source, func(path string, _ fs.DirEntry, err error) error {
		if err != nil || filepath.Ext(path) != ".go" {
			return err
		}
		text, err := os.ReadFile(path)
		total += goCodeLines(text)
		return err
	})
	return total, err
}

func (p program) run(target string, jobs int) error {
	build := exec.Command("cargo", "build", "--quiet", "--message-format", "short", "--jobs", fmt.Sprint(jobs))
	build.Dir = p.out
	build.Env = append(build.Environ(), "CARGO_TARGET_DIR="+target, "CARGO_INCREMENTAL=0")
	if out, err := build.CombinedOutput(); err != nil {
		return fmt.Errorf("its Rust does not build: %w\n%s", err, out)
	}
	expected, err := os.ReadFile(filepath.Join(p.source, "expected_output.txt"))
	if err != nil {
		return err
	}
	printed, err := exec.Command(filepath.Join(target, "debug", host.Executable(p.name))).CombinedOutput()
	if err != nil {
		return fmt.Errorf("its Rust fails: %w\n%s", err, printed)
	}
	if !bytes.Equal(printed, expected) {
		return fmt.Errorf("its Rust prints %q where Go prints %q", printed, expected)
	}
	return nil
}

func readRust(dir string) (map[string]string, error) {
	files := map[string]string{}
	err := filepath.WalkDir(dir, func(path string, _ fs.DirEntry, err error) error {
		if errors.Is(err, fs.ErrNotExist) && path == dir {
			return fs.SkipAll
		}
		if err != nil || filepath.Ext(path) != ".rs" {
			return err
		}
		text, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		name, err := filepath.Rel(dir, path)
		files[name] = string(text)
		return err
	})
	return files, err
}

func replace(dir string, files map[string]string) error {
	if err := os.RemoveAll(dir); err != nil {
		return err
	}
	for name, text := range files {
		path := filepath.Join(dir, name)
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			return err
		}
		if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
			return err
		}
	}
	return nil
}

func compare(saved, emitted map[string]string) []string {
	var problems []string
	names := slices.Concat(slices.Collect(maps.Keys(saved)), slices.Collect(maps.Keys(emitted)))
	slices.Sort(names)
	for _, name := range slices.Compact(names) {
		if saved[name] != emitted[name] {
			problems = append(problems, fmt.Sprintf("the translator no longer writes the committed rust/%s\n%s\n  read the new Rust; if people can still read it, run go run ./tools/emitted-rust -update and commit the difference", name, firstDifference(saved[name], emitted[name])))
		}
	}
	return problems
}

func firstDifference(saved, emitted string) string {
	was := strings.Split(saved, "\n")
	is := strings.Split(emitted, "\n")
	for i := range min(len(was), len(is)) {
		if was[i] != is[i] {
			return fmt.Sprintf("  line %d was %s\n  line %d is  %s", i+1, was[i], i+1, is[i])
		}
	}
	return fmt.Sprintf("  it was %d lines and is %d", len(was), len(is))
}
