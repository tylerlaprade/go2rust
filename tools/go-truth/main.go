package main

import (
	"bytes"
	"errors"
	"flag"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"sync"
	"time"
)

var fixtureRoots = []string{
	"tests",
	"tests/XFAIL",
	"cmd/go2rust-rules/testdata",
	"cmd/go2rust-rules/testdata/readable",
}

const (
	skippedList = "tools/go-truth/skipped.txt"
	removedList = "tools/go-truth/removed.txt"
)

func main() {
	runs := flag.Int("runs", 3, "how many times each program runs; every run must print the same")
	jobs := flag.Int("jobs", runtime.NumCPU(), "how many fixtures to check at once")
	timeout := flag.Duration("timeout", time.Minute, "how long one run may take")
	shard := flag.String("shard", "0/1", "which part of the fixtures to check, as part/parts, counted from 0")
	write := flag.Bool("write", false, "replace each expected_output.txt that differs with what Go printed")
	flag.Parse()

	if err := os.Chdir(repositoryRoot()); err != nil {
		fatal(err)
	}
	if err := checkInstalledGo(); err != nil {
		fatal(err)
	}
	fixtures, problems, err := findFixtures()
	if err != nil {
		fatal(err)
	}
	if flag.NArg() > 0 {
		problems = nil
		fixtures = nil
		for _, dir := range flag.Args() {
			fixtures = append(fixtures, filepath.Clean(dir))
		}
	} else {
		listProblems, err := checkLists(fixtures)
		if err != nil {
			fatal(err)
		}
		problems = append(problems, listProblems...)
		fixtures, err = part(fixtures, *shard)
		if err != nil {
			fatal(err)
		}
	}

	checker := checker{runs: *runs, timeout: *timeout, write: *write}
	problems = append(problems, checker.all(fixtures, *jobs)...)
	for _, problem := range problems {
		fmt.Println(problem)
	}
	fmt.Printf("%d fixtures run %d times with %s, %d problems\n", len(fixtures), *runs, goVersion(), len(problems))
	if len(problems) > 0 {
		os.Exit(1)
	}
}

func fatal(err error) {
	fmt.Fprintln(os.Stderr, "go-truth:", err)
	os.Exit(1)
}

func repositoryRoot() string {
	out, err := exec.Command("git", "rev-parse", "--show-toplevel").Output()
	if err != nil {
		fatal(fmt.Errorf("find the repository: %w", err))
	}
	return strings.TrimSpace(string(out))
}

func findFixtures() (fixtures, problems []string, err error) {
	for _, root := range fixtureRoots {
		entries, err := os.ReadDir(root)
		if err != nil {
			return nil, nil, err
		}
		for _, entry := range entries {
			dir := filepath.Join(root, entry.Name())
			program := exists(filepath.Join(dir, "main.go"))
			expected := exists(filepath.Join(dir, "expected_output.txt"))
			switch {
			case program && expected:
				fixtures = append(fixtures, dir)
			case program:
				problems = append(problems, dir+": has main.go and no expected_output.txt, so nothing checks what it prints")
			case expected:
				problems = append(problems, dir+": has expected_output.txt and no main.go")
			}
		}
	}
	slices.Sort(fixtures)
	return fixtures, problems, nil
}

func part(fixtures []string, shard string) ([]string, error) {
	var index, count int
	if _, err := fmt.Sscanf(shard, "%d/%d", &index, &count); err != nil || index < 0 || index >= count {
		return nil, fmt.Errorf("-shard %s is not part/parts, such as 0/4", shard)
	}
	var mine []string
	for i, dir := range fixtures {
		if i%count == index {
			mine = append(mine, dir)
		}
	}
	return mine, nil
}

func exists(path string) bool {
	_, err := os.Stat(path)
	return err == nil
}

type checker struct {
	runs    int
	timeout time.Duration
	write   bool
}

func (c checker) all(fixtures []string, jobs int) []string {
	problems := make([]string, len(fixtures))
	next := make(chan int)
	var workers sync.WaitGroup
	for range jobs {
		workers.Add(1)
		go func() {
			defer workers.Done()
			for i := range next {
				if err := c.check(fixtures[i]); err != nil {
					problems[i] = fixtures[i] + ": " + err.Error()
				}
			}
		}()
	}
	for i := range fixtures {
		next <- i
	}
	close(next)
	workers.Wait()
	return slices.DeleteFunc(problems, func(problem string) bool { return problem == "" })
}

func (c checker) check(dir string) error {
	settings, err := readSettings(dir)
	if err != nil {
		return err
	}
	temp, err := os.MkdirTemp("", "go-truth-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(temp)

	program := filepath.Join(temp, "program")
	build := exec.Command("go", "build", "-o", program, ".")
	build.Dir = dir
	if out, err := build.CombinedOutput(); err != nil {
		return fmt.Errorf("Go does not build it: %w\n%s", err, out)
	}

	var first []byte
	for run := range c.runs {
		place := filepath.Join(temp, fmt.Sprint("run", run))
		if err := os.Mkdir(place, 0o755); err != nil {
			return err
		}
		printed, status, err := settings.run(program, dir, place, c.timeout)
		if err != nil {
			return err
		}
		if status != settings.exitStatus {
			return fmt.Errorf("Go's program ends with status %d, and the fixture says %d\n%s", status, settings.exitStatus, printed)
		}
		if settings.exitStatus != 0 {
			printed = withoutPanicTrace(printed)
		}
		if run == 0 {
			first = printed
		} else if !bytes.Equal(first, printed) {
			return fmt.Errorf("Go prints something else on run %d than on run 1\n%s", run+1, difference(first, printed))
		}
	}

	path := filepath.Join(dir, "expected_output.txt")
	expected, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	if settings.exitStatus != 0 {
		expected = withoutPanicTrace(expected)
	}
	if bytes.Equal(expected, first) {
		return nil
	}
	if c.write {
		if err := os.WriteFile(path, first, 0o644); err != nil {
			return err
		}
	}
	return fmt.Errorf("expected_output.txt is not what Go prints\n%s", difference(expected, first))
}

func withoutPanicTrace(printed []byte) []byte {
	var kept []byte
	for line := range bytes.Lines(printed) {
		if bytes.HasPrefix(line, []byte("goroutine ")) && bytes.Contains(line, []byte(" [")) {
			break
		}
		if !bytes.HasPrefix(line, []byte("[signal ")) {
			kept = append(kept, line...)
		}
	}
	return append(bytes.TrimRight(kept, "\n"), '\n')
}

func difference(before, after []byte) string {
	old := slices.Collect(bytes.Lines(before))
	new := slices.Collect(bytes.Lines(after))
	for i := range max(len(old), len(new)) {
		var was, is []byte
		if i < len(old) {
			was = old[i]
		}
		if i < len(new) {
			is = new[i]
		}
		if !bytes.Equal(was, is) {
			return fmt.Sprintf("  line %d was %q\n  line %d is  %q", i+1, was, i+1, is)
		}
	}
	return ""
}

func exitStatus(err error) (int, error) {
	var exit *exec.ExitError
	if errors.As(err, &exit) && exit.Exited() {
		return exit.ExitCode(), nil
	}
	return 0, err
}
