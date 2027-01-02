package main

import (
	"bytes"
	"errors"
	"flag"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"sync"
	"time"

	"go2rust/tools/internal/host"
)

type wrongProgram struct{ error }

var fixtureRoots = []string{
	"tests",
	"tests/XFAIL",
	"cmd/go2rust/testdata",
	"cmd/go2rust/testdata/readable",
}

var formerFixtureRoots = []string{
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
	lists := flag.Bool("lists", false, "check only that every fixture, and every deleted one, is in the lists that need it, and run nothing")
	program := flag.String("program", "", "run this translated program once in the one fixture named, in place of Go's")
	printed := flag.String("printed", "", "with -program, write what the program printed to this file")
	profile := flag.String("profile", "", "with -program, the cargo profile it was built with, such as release")
	flag.Parse()

	if *program != "" && *write {
		fatal(errors.New("-program and -write cannot be combined"))
	}
	if *program != "" && flag.NArg() != 1 {
		fatal(errors.New("-program needs the one fixture the program was translated from"))
	}
	if (*program != "") != slices.Contains(knownProfiles, *profile) {
		fatal(fmt.Errorf("-program needs -profile, one of %s", strings.Join(knownProfiles, ", ")))
	}
	if *lists && (*program != "" || *write || flag.NArg() > 0) {
		fatal(errors.New("-lists checks every fixture and runs none, so it takes no fixture, -program or -write"))
	}
	if *runs < 1 || *jobs < 1 {
		fatal(errors.New("-runs and -jobs must be positive"))
	}
	c := checker{runs: *runs, timeout: *timeout, write: *write, saved: savedOnly()}
	if c.saved && c.write {
		fatal(fmt.Errorf("-write needs Go's own output, which %s=%s rules out", nativeGo, unreliable))
	}
	source := flag.Arg(0)
	if *program != "" {
		source = absolute(source)
		*program = absolute(*program)
		if *printed != "" {
			*printed = absolute(*printed)
		}
	}
	if err := os.Chdir(repositoryRoot()); err != nil {
		fatal(err)
	}
	if *program == "" || runtime.GOOS == "windows" {
		if err := checkInstalledGo(); err != nil {
			fatal(err)
		}
	}
	if runtime.GOOS == "windows" {
		w, problems, err := windowsRules()
		if err != nil {
			fatal(err)
		}
		if len(problems) > 0 {
			fatal(errors.New(strings.Join(problems, "\n")))
		}
		c.windows = &w
	}

	if *program != "" {
		open, problems, err := readOpen()
		if err != nil {
			fatal(err)
		}
		if len(problems) > 0 {
			fatal(errors.New(strings.Join(problems, "\n")))
		}
		result := c.checkTranslated(source, *program, *printed)
		if err := open.verify(filepath.Base(source), thisBuild(*profile), result); err != nil {
			if result == nil {
				fmt.Println(err)
				os.Exit(4)
			}
			_, text := errors.AsType[*wrongOutput](err)
			_, execution := errors.AsType[*wrongProgram](err)
			if !text && !execution {
				fatal(err)
			}
			fmt.Println(err)
			os.Exit(3)
		}
		return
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
		if *lists {
			fixtures = nil
		}
		fixtures, err = part(fixtures, *shard)
		if err != nil {
			fatal(err)
		}
	}

	problems = append(problems, c.all(fixtures, *jobs)...)
	for _, problem := range problems {
		fmt.Println(problem)
	}
	if c.saved {
		fmt.Printf("only fixtures listed in %s ran with Go: %s=%s\n", windowsOutputList, nativeGo, unreliable)
	}
	if c.windows != nil {
		fmt.Printf("%d fixtures checked with %s for Windows, %d problems\n", len(fixtures), goVersion(), len(problems))
	} else {
		fmt.Printf("%d fixtures run %d times with %s, %d problems\n", len(fixtures), *runs, goVersion(), len(problems))
	}
	if len(problems) > 0 {
		os.Exit(1)
	}
}

func absolute(path string) string {
	name, err := filepath.Abs(path)
	if err != nil {
		fatal(err)
	}
	return name
}

func fatal(err error) {
	fmt.Fprintln(os.Stderr, "go-truth: could not check:", err)
	os.Exit(2)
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
	unread, err := expectedOutputsOutside(fixtures, "tests")
	if err != nil {
		return nil, nil, err
	}
	return fixtures, append(problems, unread...), nil
}

func expectedOutputsOutside(fixtures []string, root string) ([]string, error) {
	var problems []string
	err := filepath.WalkDir(root, func(file string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		dir := filepath.Dir(file)
		if entry.Name() == "expected_output.txt" && filepath.Dir(dir) != root && !slices.Contains(fixtures, dir) {
			problems = append(problems, dir+": has expected_output.txt where no check looks for fixtures")
		}
		return nil
	})
	return problems, err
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
	windows *windowsPolicy
	saved   bool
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

type buildFailure struct {
	err    error
	output string
}

func (e *buildFailure) Error() string {
	return fmt.Sprintf("Go does not build it: %v\n%s", e.err, e.output)
}

func (c checker) goOutput(dir string, settings settings) ([]byte, error) {
	temp, err := os.MkdirTemp("", "go-truth-")
	if err != nil {
		return nil, err
	}
	defer os.RemoveAll(temp)

	program := filepath.Join(temp, host.Executable("program"))
	build := exec.Command("go", "build", "-o", program, ".")
	build.Dir = dir
	if out, err := build.CombinedOutput(); err != nil {
		return nil, &buildFailure{err, string(out)}
	}

	var first []byte
	for run := range c.runs {
		place := filepath.Join(temp, fmt.Sprint("run", run))
		if err := os.Mkdir(place, 0o755); err != nil {
			return nil, err
		}
		printed, status, err := settings.run(program, dir, place, c.timeout)
		if err != nil {
			return nil, err
		}
		if err := settings.checkStatus(status, printed); err != nil {
			return nil, err
		}
		printed = settings.comparable(printed)
		if run == 0 {
			first = printed
		} else if !bytes.Equal(first, printed) {
			return nil, fmt.Errorf("Go prints something else on run %d than on run 1\n%s", run+1, difference(first, printed))
		}
	}

	return first, nil
}

func (c checker) check(dir string) error {
	s, err := readSettings(dir)
	if err != nil {
		return err
	}
	if c.windows != nil {
		name := filepath.Base(dir)
		if reason, skip := c.windows.skipped[name]; skip {
			_, err := c.goOutput(dir, s)
			if err := verifyWindowsSkip(name, reason, err); err != nil {
				return err
			}
			return c.recordLive(name)
		}
	}
	_, err = c.reference(dir, s)
	return err
}

func (c checker) reference(dir string, s settings) ([]byte, error) {
	path := filepath.Join(dir, "expected_output.txt")
	expected, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	empty := len(expected) == 0
	expected = s.comparable(expected)
	if c.saved && c.windows.different[filepath.Base(dir)] == "" {
		return expected, nil
	}
	actual, err := c.liveOutput(dir, s)
	if err != nil {
		return nil, err
	}
	if c.windows != nil {
		name := filepath.Base(dir)
		if !c.write || !empty || c.windows.different[name] != "" {
			compared, err := c.windows.reference(name, expected, actual)
			if err != nil {
				return nil, err
			}
			return compared, c.recordLive(name)
		}
	}
	if bytes.Equal(expected, actual) {
		return actual, nil
	}
	if c.write {
		if err := os.WriteFile(path, actual, 0o644); err != nil {
			return nil, err
		}
	}
	return nil, fmt.Errorf("expected_output.txt is not what Go prints\n%s", difference(expected, actual))
}

func (c checker) checkTranslated(dir, program, printedFile string) error {
	settings, err := readSettings(dir)
	if err != nil {
		return err
	}
	var expected []byte
	if c.windows == nil {
		expected, err = os.ReadFile(filepath.Join(dir, "expected_output.txt"))
	} else {
		expected, err = c.reference(dir, settings)
	}
	if err != nil {
		return err
	}
	place, err := os.MkdirTemp("", "go-truth-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(place)

	printed, status, runErr := settings.run(program, dir, place, max(c.timeout, settings.translatedLimit))
	if printedFile != "" {
		if err := os.WriteFile(printedFile, printed, 0o644); err != nil {
			return err
		}
	}
	if runErr != nil {
		return runErr
	}
	if err := settings.checkStatus(status, printed); err != nil {
		return &wrongProgram{err}
	}
	expected, printed = settings.comparable(expected), settings.comparable(printed)
	if !bytes.Equal(expected, printed) {
		return &wrongOutput{difference(expected, printed)}
	}
	return nil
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
