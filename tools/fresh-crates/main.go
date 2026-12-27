package main

import (
	"errors"
	"flag"
	"fmt"
	"go/version"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"

	"go2rust/cmd/go2rust-rules/ports"
	"go2rust/rules"
	"go2rust/tools/internal/host"
)

const mostShown = 20

const everyTargetFolder = "go"

var everyTarget = ports.All()

var sample = []string{
	"cmd/go2rust-rules/testdata/reuse/one",
	"cmd/go2rust-rules/testdata/files_processes_http",
	"cmd/go2rust-rules/testdata/system_only_files",
	"cmd/go2rust-rules/testdata/readable/inventory",
	"cmd/go2rust-rules/testdata/readable/worker_pool",
	"cmd/go2rust-rules/testdata/reuse/two",
}

func main() {
	used := flag.String("cache", "", "check the standard library crates in this cache, which other translations filled, in place of the sample programs")
	translator := flag.String("translator", "", "the go2rust-rules that filled -cache")
	targets := flag.String("targets", strings.Join(everyTarget, ","), "the targets to translate the sample programs for")
	work := flag.String("work", filepath.Join(os.TempDir(), "go2rust-fresh-crates"), "where translations are kept")
	flag.Parse()

	problems, err := check(*used, *translator, *targets, *work)
	if err != nil {
		fmt.Fprintln(os.Stderr, "fresh-crates:", err)
		os.Exit(1)
	}
	for _, problem := range problems[:min(len(problems), mostShown)] {
		fmt.Println(problem)
	}
	if len(problems) > 0 {
		fmt.Printf("%d differences from a fresh translation\n", len(problems))
		os.Exit(1)
	}
}

func check(used, translator, targets, work string) ([]string, error) {
	root, err := exec.Command("git", "rev-parse", "--show-toplevel").Output()
	if err != nil {
		return nil, fmt.Errorf("find the repository: %w", err)
	}
	repository := strings.TrimSpace(string(root))
	work, err = filepath.Abs(work)
	if err != nil {
		return nil, err
	}
	if err := os.RemoveAll(work); err != nil {
		return nil, err
	}
	if err := os.MkdirAll(work, 0o755); err != nil {
		return nil, err
	}
	t := translation{translator: translator, runtime: filepath.Join(repository, "rt"), targets: targets}
	if used != "" {
		if translator == "" {
			return nil, errors.New("-cache needs the -translator that filled it")
		}
		return t.checkUsed(used, work)
	}
	t.translator = filepath.Join(work, host.Executable("go2rust-rules"))
	if err := buildTranslator(repository, t.translator); err != nil {
		return nil, err
	}
	var programs []string
	for _, program := range sample {
		programs = append(programs, filepath.Join(repository, program))
	}
	return t.checkSample(programs, work)
}

func buildTranslator(repository, output string, flags ...string) error {
	build := exec.Command("go", slices.Concat([]string{"build"}, flags, []string{"-o", output, "./cmd/go2rust-rules"})...)
	build.Dir = repository
	if out, err := build.CombinedOutput(); err != nil {
		return fmt.Errorf("build the translator: %w\n%s", err, out)
	}
	return nil
}

type translation struct {
	translator, runtime, targets string
	environment                  []string
}

func (t translation) command(program, cache, out string) *exec.Cmd {
	cmd := exec.Command(t.translator, "-runtime", t.runtime, "-targets", t.targets, "-cache", cache, program, out)
	cmd.Env = append(os.Environ(), t.environment...)
	return cmd
}

func (t translation) run(program, cache, out string) error {
	if text, err := t.command(program, cache, out).CombinedOutput(); err != nil {
		return fmt.Errorf("translate %s: %w\n%s", program, err, text)
	}
	return nil
}

func (t translation) checkSample(programs []string, work string) ([]string, error) {
	alone := map[string]tree{}
	for _, program := range programs {
		dir := filepath.Join(work, "alone", filepath.Base(program))
		if err := t.run(program, filepath.Join(dir, "cache"), filepath.Join(dir, "out", filepath.Base(program))); err != nil {
			return nil, err
		}
		files, err := readTree(dir)
		if err != nil {
			return nil, err
		}
		alone[program] = files
	}
	backward := slices.Clone(programs)
	slices.Reverse(backward)
	var problems []string
	for name, order := range map[string][]string{"in order": programs, "in reverse": backward} {
		dir := filepath.Join(work, "shared", name)
		for _, program := range slices.Concat(order, order[:1]) {
			if err := t.run(program, filepath.Join(dir, "cache"), filepath.Join(dir, "out", filepath.Base(program))); err != nil {
				return nil, err
			}
			shared, err := readTree(dir)
			if err != nil {
				return nil, err
			}
			fresh := alone[program]
			for _, difference := range differences(shared.inFoldersOf(fresh), fresh) {
				problems = append(problems, fmt.Sprintf("%s, after %s: %s", name, filepath.Base(program), difference))
			}
		}
		fmt.Printf("%d programs share one cache %s\n", len(programs), name)
	}
	return problems, nil
}

func (t translation) checkUsed(used, work string) ([]string, error) {
	folders, err := os.ReadDir(used)
	if err != nil {
		return nil, err
	}
	var problems []string
	checked := 0
	for _, folder := range folders {
		if !folder.IsDir() {
			continue
		}
		targets, err := targetsOf(folder.Name())
		if err != nil {
			return nil, err
		}
		t.targets = strings.Join(targets, ",")
		found, err := t.checkFolder(used, folder.Name(), filepath.Join(work, folder.Name()))
		if err != nil {
			return nil, err
		}
		problems = append(problems, found...)
		checked++
	}
	if checked == 0 {
		return nil, fmt.Errorf("%s holds no folder of crates", used)
	}
	return problems, nil
}

func targetsOf(folder string) ([]string, error) {
	if folder == everyTargetFolder {
		return everyTarget, nil
	}
	named, ok := strings.CutPrefix(folder, everyTargetFolder+"-")
	if !ok {
		return nil, fmt.Errorf("the folder %s does not say which targets its crates are for", folder)
	}
	names := strings.Split(named, "-")
	var targets []string
	for _, target := range everyTarget {
		if slices.Contains(names, strings.ReplaceAll(target, "/", "_")) {
			targets = append(targets, target)
		}
	}
	if len(targets) != len(names) {
		return nil, fmt.Errorf("the folder %s names a target that is not one of %s", folder, strings.Join(everyTarget, ", "))
	}
	return targets, nil
}

func (t translation) checkFolder(used, folder, work string) ([]string, error) {
	paths, err := standardPackages(strings.Split(t.targets, ","))
	if err != nil {
		return nil, err
	}
	kept, err := readTree(used)
	if err != nil {
		return nil, err
	}
	kept = kept.under(folder)
	standard := map[string]bool{}
	for _, path := range paths {
		standard[rules.CrateName(path)] = true
	}
	kept = kept.crates(standard)
	var imports []string
	have := map[string]bool{}
	for file := range kept {
		have[filepath.Base(filepath.Dir(file))] = true
	}
	for _, path := range paths {
		if have[rules.CrateName(path)] && importable(path) {
			imports = append(imports, path)
		}
	}
	if len(imports) == 0 {
		return nil, fmt.Errorf("%s holds no crate of a package a program can import", filepath.Join(used, folder))
	}
	program := filepath.Join(work, "every")
	if err := writeProgram(program, imports); err != nil {
		return nil, err
	}
	cache := filepath.Join(work, "fresh")
	if err := t.run(program, cache, filepath.Join(work, "out")); err != nil {
		return nil, err
	}
	fresh, err := readTree(cache)
	if err != nil {
		return nil, err
	}
	fmt.Printf("%d crates in %s, compared with a fresh translation of %d imports\n", len(have), filepath.Join(used, folder), len(imports))
	return differences(kept, fresh.crates(have)), nil
}

func writeProgram(dir string, imports []string) error {
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return err
	}
	release, err := goRelease()
	if err != nil {
		return err
	}
	var text strings.Builder
	text.WriteString("package main\n\n")
	for _, path := range imports {
		fmt.Fprintf(&text, "import _ %q\n", path)
	}
	text.WriteString("\nfunc main() {}\n")
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte("module every\n\ngo "+release+"\n"), 0o644); err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(dir, "main.go"), []byte(text.String()), 0o644)
}

func goRelease() (string, error) {
	out, err := exec.Command("go", "env", "GOVERSION").Output()
	if err != nil {
		return "", fmt.Errorf("go env GOVERSION: %w", err)
	}
	return strings.TrimPrefix(version.Lang(strings.TrimSpace(string(out))), "go"), nil
}

func standardPackages(targets []string) ([]string, error) {
	found := map[string]bool{}
	for _, target := range targets {
		system, processor, _ := strings.Cut(target, "/")
		list := exec.Command("go", "list", "std")
		list.Env = append(os.Environ(), "CGO_ENABLED=0", "GOOS="+system, "GOARCH="+processor)
		out, err := list.Output()
		if err != nil {
			return nil, fmt.Errorf("go list std for %s: %w", target, err)
		}
		for _, path := range strings.Fields(string(out)) {
			found[path] = true
		}
	}
	var paths []string
	for path := range found {
		paths = append(paths, path)
	}
	slices.Sort(paths)
	return paths, nil
}

func importable(path string) bool {
	return !slices.Contains(strings.Split(path, "/"), "internal") && !strings.HasPrefix(path, "vendor/")
}
