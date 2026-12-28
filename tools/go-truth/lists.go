package main

import (
	"fmt"
	"go/version"
	"os"
	"os/exec"
	"path"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
)

func goVersion() string {
	out, err := exec.Command("go", "env", "GOVERSION").Output()
	if err != nil {
		fatal(fmt.Errorf("go env GOVERSION: %w", err))
	}
	return strings.TrimSpace(string(out))
}

func checkInstalledGo() error {
	module, err := os.ReadFile("go.mod")
	if err != nil {
		return err
	}
	match := regexp.MustCompile(`(?m)^go (\S+)$`).FindSubmatch(module)
	if match == nil {
		return fmt.Errorf("go.mod names no Go version")
	}
	return matchGo("go"+string(match[1]), goVersion())
}

func matchGo(required, installed string) error {
	if version.Lang(required) == version.Lang(installed) && version.Compare(installed, required) >= 0 {
		return nil
	}
	return fmt.Errorf("go.mod names %s, and the go command here is %s; set GOTOOLCHAIN to a release of %s", required, installed, version.Lang(required))
}

func checkLists(fixtures []string) ([]string, error) {
	present := map[string]bool{}
	for _, dir := range fixtures {
		present[filepath.Base(dir)] = true
	}
	skipped, problems, err := readList(skippedList)
	if err != nil {
		return nil, err
	}
	for name := range skipped {
		if !present[name] {
			problems = append(problems, fmt.Sprintf("%s: %s is not a fixture", skippedList, name))
		}
	}
	windows, more, err := windowsRules()
	if err != nil {
		return nil, err
	}
	problems = append(problems, more...)
	problems = append(problems, windows.checkNames(present)...)
	open, more, err := readOpen()
	if err != nil {
		return nil, err
	}
	problems = append(problems, more...)
	problems = append(problems, open.checkNames(present, windows.skipped)...)
	removed, removedProblems, err := readList(removedList)
	if err != nil {
		return nil, err
	}
	problems = append(problems, removedProblems...)
	deleted, err := deletedFixtures()
	if err != nil {
		return nil, err
	}
	problems = append(problems, compareRemoved(present, removed, deleted)...)
	slices.Sort(problems)
	return problems, nil
}

func readList(file string) (map[string]string, []string, error) {
	text, err := os.ReadFile(file)
	if err != nil {
		return nil, nil, err
	}
	entries, problems := parseList(file, string(text))
	return entries, problems, nil
}

func parseList(file, text string) (entries map[string]string, problems []string) {
	entries = map[string]string{}
	for line := range strings.Lines(text) {
		name, reason, _ := strings.Cut(strings.TrimSpace(line), ":")
		reason = strings.TrimSpace(reason)
		if reason == "" {
			problems = append(problems, fmt.Sprintf("%s: %q needs the form name: reason", file, name))
		}
		if _, ok := entries[name]; ok {
			problems = append(problems, fmt.Sprintf("%s: %s is listed twice", file, name))
		}
		entries[name] = reason
	}
	return entries, problems
}

func deletedFixtures() ([]string, error) {
	shallow, err := exec.Command("git", "rev-parse", "--is-shallow-repository").Output()
	if err != nil {
		return nil, fmt.Errorf("git rev-parse: %w", err)
	}
	if strings.TrimSpace(string(shallow)) == "true" {
		return nil, fmt.Errorf("this clone has no history, so a deleted fixture would not show; run git fetch --unshallow --filter=blob:none")
	}
	args := []string{"log", "-m", "--first-parent", "--no-renames", "--diff-filter=D", "--name-only", "--format=", "--"}
	for _, root := range slices.Concat(fixtureRoots, formerFixtureRoots) {
		args = append(args, ":(glob)"+root+"/*/main.go")
	}
	out, err := exec.Command("git", args...).Output()
	if err != nil {
		return nil, fmt.Errorf("git log: %w", err)
	}
	var names []string
	for _, file := range strings.Fields(string(out)) {
		names = append(names, path.Base(path.Dir(file)))
	}
	return names, nil
}

func compareRemoved(present map[string]bool, removed map[string]string, deleted []string) []string {
	var problems []string
	gone := map[string]bool{}
	for _, name := range deleted {
		if present[name] || gone[name] {
			continue
		}
		gone[name] = true
		if _, ok := removed[name]; !ok {
			problems = append(problems, fmt.Sprintf("%s was deleted; add it to %s with the reason", name, removedList))
		}
	}
	for name := range removed {
		if !gone[name] {
			problems = append(problems, fmt.Sprintf("%s: %s was never deleted, or is back", removedList, name))
		}
	}
	return problems
}
