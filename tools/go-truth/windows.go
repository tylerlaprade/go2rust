package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
)

const windowsOutputList = "tools/go-truth/windows-output.txt"
const windowsSkipList = "tools/go-truth/skipped-windows.txt"
const windowsOpenList = "tools/go-truth/open-windows.txt"

const (
	nativeGo   = "GO2RUST_NATIVE_GO"
	unreliable = "unreliable"

	liveComparisons  = "GO2RUST_LIVE_COMPARISONS"
	attemptsWithGo   = 5
	affectedAttempts = "%s: this machine's Go can corrupt its own memory; attempt %d of %d with it failed: %v\n"
)

type windowsPolicy struct {
	different, skipped, open map[string]string
}

func windowsRules() (windowsPolicy, []string, error) {
	different, problems, err := readList(windowsOutputList)
	if err != nil {
		return windowsPolicy{}, nil, err
	}
	skipped, more, err := readList(windowsSkipList)
	if err != nil {
		return windowsPolicy{}, nil, err
	}
	problems = append(problems, more...)
	open, more, err := readList(windowsOpenList)
	if err != nil {
		return windowsPolicy{}, nil, err
	}
	problems = append(problems, more...)
	for name, reason := range open {
		if !openIssue.MatchString(reason) {
			problems = append(problems, fmt.Sprintf("%s: %s needs the number of an open issue, such as #1", windowsOpenList, name))
		}
		if _, ok := skipped[name]; ok {
			problems = append(problems, fmt.Sprintf("%s cannot be both skipped and open on Windows", name))
		}
	}
	for name, reason := range skipped {
		if _, err := windowsDiagnostic(name, reason); err != nil {
			problems = append(problems, err.Error())
		}
		if _, ok := different[name]; ok {
			problems = append(problems, fmt.Sprintf("%s cannot be both skipped and compared with Windows Go", name))
		}
	}
	return windowsPolicy{different, skipped, open}, problems, nil
}

func savedOnly() bool {
	value := os.Getenv(nativeGo)
	if value != "" && value != unreliable {
		fatal(fmt.Errorf("%s is %q; the only setting is %s", nativeGo, value, unreliable))
	}
	return value == unreliable && runtime.GOOS == "windows"
}

func (c checker) liveOutput(dir string, s settings) ([]byte, error) {
	if !c.saved {
		return c.goOutput(dir, s)
	}
	return retried(filepath.Base(dir), func() ([]byte, error) { return c.goOutput(dir, s) })
}

func retried(name string, run func() ([]byte, error)) ([]byte, error) {
	var failure error
	for attempt := 1; attempt <= attemptsWithGo; attempt++ {
		var printed []byte
		if printed, failure = run(); failure == nil {
			fmt.Printf("%s: compared with Go on a machine where Go can corrupt its own memory, at attempt %d\n", name, attempt)
			return printed, nil
		}
		fmt.Fprintf(os.Stderr, affectedAttempts, name, attempt, attemptsWithGo, failure)
	}
	return nil, failure
}

func (c checker) recordLive(name string) error {
	path := os.Getenv(liveComparisons)
	if path == "" || c.saved {
		return nil
	}
	file, err := os.OpenFile(path, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
	if err != nil {
		return err
	}
	_, err = file.WriteString(name + "\n")
	return errors.Join(err, file.Close())
}

func windowsDiagnostic(name, entry string) (string, error) {
	diagnostic, reason, ok := strings.Cut(entry, " | ")
	if !ok || strings.TrimSpace(diagnostic) == "" || strings.TrimSpace(reason) == "" {
		return "", fmt.Errorf("%s: %s needs a Go diagnostic and a reason separated by |", windowsSkipList, name)
	}
	return diagnostic, nil
}

func verifyWindowsSkip(name, entry string, failure error) error {
	diagnostic, err := windowsDiagnostic(name, entry)
	if err != nil {
		return err
	}
	if failure == nil {
		return fmt.Errorf("%s runs with Go on Windows now; remove it from %s", name, windowsSkipList)
	}
	build, ok := failure.(*buildFailure)
	if !ok || !strings.Contains(build.output, diagnostic) {
		return fmt.Errorf("expected %q on Windows, got %w", diagnostic, failure)
	}
	return nil
}

var openIssue = regexp.MustCompile(`#\d+`)

type wrongOutput struct{ difference string }

func (e *wrongOutput) Error() string {
	return "the translated program does not print what Go prints\n" + e.difference
}

func (w *windowsPolicy) verifyOpen(name string, failure error) error {
	if w == nil || w.open[name] == "" {
		return failure
	}
	if failure == nil {
		return fmt.Errorf("%s prints what Go prints on Windows now; remove it from %s (%s)", name, windowsOpenList, w.open[name])
	}
	wrong, ok := errors.AsType[*wrongOutput](failure)
	if !ok {
		return failure
	}
	fmt.Printf("%s is open on Windows (%s)\n%s\n", name, w.open[name], wrong.difference)
	return nil
}

func (w windowsPolicy) checkNames(present map[string]bool) []string {
	var problems []string
	for file, names := range map[string]map[string]string{windowsOutputList: w.different, windowsSkipList: w.skipped, windowsOpenList: w.open} {
		for name := range names {
			if !present[name] {
				problems = append(problems, fmt.Sprintf("%s: %s is not a fixture", file, name))
			}
		}
	}
	slices.Sort(problems)
	return problems
}

func (w windowsPolicy) reference(name string, saved, actual []byte) ([]byte, error) {
	reason, listed := w.different[name]
	if bytes.Equal(saved, actual) {
		if listed {
			return nil, fmt.Errorf("%s matches its saved output on Windows now; remove it from %s (%s)", name, windowsOutputList, reason)
		}
		return actual, nil
	}
	if !listed {
		return nil, fmt.Errorf("Windows Go differs from expected_output.txt; review %s before listing it in %s\n%s", name, windowsOutputList, difference(saved, actual))
	}
	return actual, nil
}
