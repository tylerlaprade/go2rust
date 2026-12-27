package main

import (
	"errors"
	"fmt"
	"regexp"
	"runtime"
	"slices"
	"strings"
)

const openList = "tools/go-truth/open.txt"

var openIssue = regexp.MustCompile(`#\d+`)

var (
	knownSystems    = []string{"darwin", "linux", "windows"}
	knownProcessors = []string{"amd64", "arm64"}
	knownProfiles   = []string{"dev", "release"}
)

type build struct {
	system, processor, profile string
}

func thisBuild(profile string) build {
	return build{runtime.GOOS, runtime.GOARCH, profile}
}

type openFixture struct {
	where  []string
	reason string
}

func (o openFixture) appliesTo(b build) bool {
	return !slices.ContainsFunc(o.where, func(word string) bool {
		return !slices.Contains([]string{b.system, b.processor, b.profile}, word)
	})
}

type openFixtures map[string]openFixture

func readOpen() (openFixtures, []string, error) {
	entries, problems, err := readList(openList)
	if err != nil {
		return nil, nil, err
	}
	open, more := parseOpen(entries)
	return open, append(problems, more...), nil
}

func parseOpen(entries map[string]string) (openFixtures, []string) {
	open := openFixtures{}
	var problems []string
	for name, entry := range entries {
		where, reason, _ := strings.Cut(entry, " | ")
		words := strings.Fields(where)
		if len(words) == 0 || slices.ContainsFunc(words, func(word string) bool {
			return !slices.Contains(slices.Concat(knownSystems, knownProcessors, knownProfiles), word)
		}) {
			problems = append(problems, fmt.Sprintf("%s: %s needs to say where it is open, such as amd64 release", openList, name))
		}
		if !openIssue.MatchString(reason) {
			problems = append(problems, fmt.Sprintf("%s: %s needs the number of an open issue, such as #1", openList, name))
		}
		open[name] = openFixture{words, reason}
	}
	return open, problems
}

type wrongOutput struct{ difference string }

func (e *wrongOutput) Error() string {
	return "the translated program does not print what Go prints\n" + e.difference
}

func (o openFixtures) verify(name string, b build, failure error) error {
	entry, listed := o[name]
	if !listed || !entry.appliesTo(b) {
		return failure
	}
	where := strings.Join(entry.where, " ")
	if failure == nil {
		return fmt.Errorf("%s prints what Go prints on %s now; remove it from %s (%s)", name, where, openList, entry.reason)
	}
	wrong, ok := errors.AsType[*wrongOutput](failure)
	if !ok {
		return failure
	}
	fmt.Printf("%s is open on %s (%s)\n%s\n", name, where, entry.reason, wrong.difference)
	return nil
}

func (o openFixtures) checkNames(present map[string]bool, skippedOnWindows map[string]string) []string {
	var problems []string
	for name, entry := range o {
		if !present[name] {
			problems = append(problems, fmt.Sprintf("%s: %s is not a fixture", openList, name))
		}
		if _, skipped := skippedOnWindows[name]; skipped && slices.Contains(entry.where, "windows") {
			problems = append(problems, fmt.Sprintf("%s cannot be both skipped and open on Windows", name))
		}
	}
	return problems
}
