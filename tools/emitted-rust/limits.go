package main

import (
	"fmt"
	"go/scanner"
	"go/token"
	"maps"
	"regexp"
	"slices"
	"strings"
)

const (
	mostRustForOneGoLine           = 8.1
	mostRustForOneGoLineAltogether = 5.2
)

var failing = map[string]string{}

var (
	unsafeCode      = regexp.MustCompile(`\bunsafe\b`)
	conditionalCode = regexp.MustCompile(`\bcfg(_attr)?\b`)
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
		rustLines += codeLines(emitted[name])
	}
	return append(problems, overLength(rustLines, goLines, mostRustForOneGoLine)...)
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
