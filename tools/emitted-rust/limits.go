package main

import (
	"fmt"
	"go/scanner"
	"go/token"
	"maps"
	"os"
	"os/exec"
	"regexp"
	"slices"
	"strings"
)

const (
	mostRustForOneGoLine           = 3.52
	mostRustForOneGoLineAltogether = 2.86
)

var failing = map[string]string{}

var (
	unsafeCode      = regexp.MustCompile(`\bunsafe\b`)
	conditionalCode = regexp.MustCompile(`\bcfg(_attr)?\b`)
	topLevelItem    = regexp.MustCompile(`(?m)^[a-z]`)
	supportItem     = regexp.MustCompile(`^(go_\w+!|fn __|impl\b[^;]*\sfor\s)`)
	methodTrait     = regexp.MustCompile(`(?m)^pub trait (\w+)`)
)

func overLimits(emitted map[string]string, goLines int) []string {
	var problems []string
	rustLines := 0
	for _, name := range slices.Sorted(maps.Keys(emitted)) {
		number := 0
		for line := range strings.Lines(emitted[name]) {
			number++
			if isComment(line) {
				continue
			}
			if unsafeCode.MatchString(line) {
				problems = append(problems, fmt.Sprintf("rust/%s:%d has unsafe code: %s", name, number, strings.TrimSpace(line)))
			}
			if conditionalCode.MatchString(line) {
				problems = append(problems, fmt.Sprintf("rust/%s:%d is only for some systems, and the Go is for all: %s", name, number, strings.TrimSpace(line)))
			}
		}
		if strings.HasSuffix(name, "_go.rs") {
			for _, problem := range programAfterSupport(emitted[name]) {
				problems = append(problems, "rust/"+name+":"+problem)
			}
			if err := readableByRustfmt(emitted[name]); err != nil {
				problems = append(problems, fmt.Sprintf("rust/%s is not formatted, because rustfmt can't read it: %v", name, err))
			}
		}
		rustLines += codeLines(emitted[name])
	}
	return append(problems, overLength(rustLines, goLines, mostRustForOneGoLine)...)
}

func readableByRustfmt(text string) error {
	config, err := os.CreateTemp("", "go2rust-rustfmt-*.toml")
	if err != nil {
		return err
	}
	defer os.Remove(config.Name())
	if err := config.Close(); err != nil {
		return err
	}
	cmd := exec.Command("rustfmt", "--edition", "2021", "--config-path", config.Name())
	cmd.Stdin = strings.NewReader(text)
	var complaint strings.Builder
	cmd.Stderr = &complaint
	if err := cmd.Run(); err != nil {
		return fmt.Errorf("%w\n%s", err, complaint.String())
	}
	return nil
}

func programAfterSupport(text string) []string {
	var problems []string
	var methods []string
	for _, declared := range methodTrait.FindAllStringSubmatch(text, -1) {
		methods = append(methods, declared[1])
	}
	ownMethods := func(head string) bool {
		trait, _, ok := strings.Cut(head, " for Ptr<")
		return ok && slices.ContainsFunc(methods, func(name string) bool {
			return strings.HasSuffix(trait, " "+name) || strings.Contains(trait, " "+name+"<")
		})
	}
	support := 0
	for _, at := range topLevelItem.FindAllStringIndex(text, -1) {
		head, _, _ := strings.Cut(text[at[0]:], "{")
		line := strings.Count(text[:at[0]], "\n") + 1
		switch {
		case strings.HasPrefix(head, "go_metadata!"):
			problems = append(problems, fmt.Sprintf("%d has a package type table that belongs in types.rs", line))
		case supportItem.MatchString(head) && !ownMethods(head):
			if support == 0 {
				support = line
			}
		case support > 0:
			first, _, _ := strings.Cut(head, "\n")
			problems = append(problems, fmt.Sprintf("%d is the program's own code after support code, which starts at line %d: %s", line, support, strings.TrimSpace(first)))
		}
	}
	return problems
}

func overLength(rustLines, goLines int, most float64) []string {
	ratio := float64(rustLines) / float64(goLines)
	if ratio <= most {
		return nil
	}
	return []string{fmt.Sprintf("%d lines of Rust for %d of Go is %.2f for one, over the limit of %.2f", rustLines, goLines, ratio, most)}
}

func codeLines(text string) int {
	count := 0
	for line := range strings.Lines(text) {
		if strings.TrimSpace(line) != "" && !isComment(line) {
			count++
		}
	}
	return count
}

func goCodeLines(text []byte) int {
	file := token.NewFileSet().AddFile("", -1, len(text))
	var tokens scanner.Scanner
	tokens.Init(file, text, nil, 0)
	lines := map[int]bool{}
	for {
		at, kind, literal := tokens.Scan()
		if kind == token.EOF {
			return len(lines)
		}
		if kind == token.SEMICOLON && literal == "\n" {
			continue
		}
		first := file.Line(at)
		for i := range strings.Count(literal, "\n") + 1 {
			lines[first+i] = true
		}
	}
}

func isComment(line string) bool {
	return strings.HasPrefix(strings.TrimSpace(line), "//")
}
