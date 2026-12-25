package main

import (
	"bytes"
	"fmt"
	"os"
	"runtime"
	"slices"
	"strings"
)

const windowsOutputList = "tools/go-truth/windows-output.txt"
const windowsSkipList = "tools/go-truth/skipped-windows.txt"

const (
	nativeGo   = "GO2RUST_NATIVE_GO"
	unreliable = "unreliable"
)

type windowsPolicy struct {
	different, skipped map[string]string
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
	for name, reason := range skipped {
		if _, err := windowsDiagnostic(name, reason); err != nil {
			problems = append(problems, err.Error())
		}
		if _, ok := different[name]; ok {
			problems = append(problems, fmt.Sprintf("%s cannot be both skipped and compared with Windows Go", name))
		}
	}
	return windowsPolicy{different, skipped}, problems, nil
}

func savedOnly() bool {
	value := os.Getenv(nativeGo)
	if value != "" && value != unreliable {
		fatal(fmt.Errorf("%s is %q; the only setting is %s", nativeGo, value, unreliable))
	}
	return value == unreliable && runtime.GOOS == "windows"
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

func (w windowsPolicy) checkNames(present map[string]bool) []string {
	var problems []string
	for file, names := range map[string]map[string]string{windowsOutputList: w.different, windowsSkipList: w.skipped} {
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
