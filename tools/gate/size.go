package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"go/scanner"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
)

type size struct {
	tokens, lines                     int
	libraryLines, libraryOther        int
	names, comments, missing, outside []string
}

type growth struct {
	what    string
	was, is int
	added   []string
}

func (s size) growthFrom(before size, libraryLimit int) []growth {
	var grown []growth
	for _, g := range []growth{
		{what: "tokens", was: before.tokens, is: s.tokens},
		{what: "lines", was: before.lines, is: s.lines},
		{what: "names that aren't in its Go", was: len(before.names), is: len(s.names), added: added(before.names, s.names)},
		{what: "comments that aren't in its Go", was: len(before.comments), is: len(s.comments), added: added(before.comments, s.comments)},
	} {
		if g.is > g.was {
			grown = append(grown, g)
		}
	}
	for _, g := range []growth{
		{what: "comments of its Go left out", was: len(before.missing), is: len(s.missing), added: added(before.missing, s.missing)},
		{what: "packages from outside its folder", was: len(before.outside), is: len(s.outside), added: added(before.outside, s.outside)},
	} {
		if len(g.added) > 0 {
			grown = append(grown, g)
		}
	}
	for _, g := range []struct {
		what           string
		was, is, limit int
	}{
		{"library lines", before.libraryLines, s.libraryLines, libraryLimit},
		{"lines in its library's other files", before.libraryOther, s.libraryOther, libraryLimit / 20},
	} {
		if allowed := max(g.was, min(g.limit, g.was*105/100)); g.is > allowed {
			grown = append(grown, growth{what: fmt.Sprintf("%s, where %d are allowed", g.what, allowed), was: g.was, is: g.is})
		}
	}
	return grown
}

func absent(lines, other []string) []string {
	text := " " + strings.Join(added(lines, other), " ") + " "
	var missing []string
	for _, line := range added(other, lines) {
		left, right, ok := strings.Cut(text, " "+line+" ")
		if ok {
			text = left + " " + right
		} else {
			missing = append(missing, line)
		}
	}
	return missing
}

func added(before, now []string) []string {
	left := slices.Clone(before)
	return slices.DeleteFunc(slices.Clone(now), func(one string) bool {
		if i := slices.Index(left, one); i >= 0 {
			left = slices.Delete(left, i, i+1)
			return true
		}
		return false
	})
}

func (g growth) String() string {
	text := fmt.Sprintf("%d %s, was %d", g.is, g.what, g.was)
	if len(g.added) > 0 {
		text += fmt.Sprintf(" (new: %s)", strings.Join(g.added[:min(len(g.added), 5)], ", "))
	}
	return text
}

const libraryLimits = "tools/gate/library.tsv"

func limitsIn(text string) (map[string]int, error) {
	limits := map[string]int{}
	for line := range strings.Lines(text) {
		program, limit, _ := strings.Cut(strings.TrimRight(line, "\n"), "\t")
		n, err := strconv.Atoi(limit)
		if _, twice := limits[program]; err != nil || twice {
			return nil, fmt.Errorf("%s: %q isn't one more program and its limit", libraryLimits, line)
		}
		limits[program] = n
	}
	return limits, nil
}

func (g *gate) compile(t *translator, p program) (string, error) {
	out, err := run(command{
		dir:  t.output(p),
		env:  []string{"CARGO_TARGET_DIR=" + t.target, "CARGO_INCREMENTAL=0"},
		name: "cargo", args: []string{"build", "--quiet", "--jobs", strconv.Itoa(g.jobs), "--message-format=json"},
	})
	if err != nil {
		if complaints := errorsIn(out); complaints != "" {
			return "", &rejected{complaints, err}
		}
		return "", fmt.Errorf("Cargo could not check %s: %w", p.name, err)
	}
	for line := range bytes.Lines(out) {
		var message struct{ Executable string }
		if err := json.Unmarshal(line, &message); err != nil {
			return "", err
		}
		if message.Executable != "" {
			return message.Executable, nil
		}
	}
	return "", fmt.Errorf("Cargo built no program from %s", t.output(p))
}

type rejected struct {
	complaints string
	err        error
}

func (r *rejected) Error() string {
	return "it doesn't compile: " + r.err.Error() + "\n" + r.complaints
}

func errorsIn(messages []byte) string {
	var all []string
	for line := range bytes.Lines(messages) {
		var message struct {
			Reason    string
			PackageID string `json:"package_id"`
			Message   struct{ Level, Rendered string }
		}
		if json.Unmarshal(line, &message) == nil && message.Reason == "compiler-message" && strings.HasPrefix(message.PackageID, "path+file:") && message.Message.Level == "error" {
			all = append(all, message.Message.Rendered)
		}
	}
	return lastLines(strings.Join(all, ""), 40)
}

func (g *gate) measure(t *translator, p program, own []string) (size, error) {
	var s size
	var sources []string
	out := t.output(p)
	for _, dir := range slices.Concat(own, []string{out}) {
		err := filepath.WalkDir(dir, func(path string, entry fs.DirEntry, err error) error {
			if err != nil || entry.IsDir() || path == filepath.Join(out, "Cargo.lock") {
				return err
			}
			text, err := os.ReadFile(path)
			rust := filepath.Ext(path) == ".rs"
			switch library := dir == out && t.isTheTranslatorsOwn(path); {
			case library && rust:
				s.libraryLines += lines(text)
			case library || strings.HasPrefix(entry.Name(), ".go2rust-"):
				s.libraryOther += lines(text)
			default:
				s.lines += lines(text)
				if rust {
					sources = append(sources, path)
				}
			}
			return err
		})
		if err != nil {
			return s, err
		}
	}
	goNames, goComments, err := goWords(p.source())
	if err != nil {
		return s, err
	}
	counted, err := run(command{name: g.counter, args: sources})
	if err != nil {
		return s, err
	}
	for line := range strings.Lines(string(counted)) {
		kind, value, _ := strings.Cut(strings.TrimRight(line, "\n"), "\t")
		switch kind {
		case "tokens":
			n, err := strconv.Atoi(value)
			if err != nil {
				return s, err
			}
			s.tokens += n
		case "name":
			if !goNames[plain(value)] {
				s.names = append(s.names, value)
			}
		case "comment":
			s.comments = append(s.comments, strings.TrimSpace(value))
		default:
			return s, fmt.Errorf("the counter printed %q", line)
		}
	}
	slices.Sort(s.names)
	s.missing, s.comments = absent(goComments, s.comments), absent(s.comments, goComments)
	slices.Sort(s.comments)
	return s, nil
}

func lines(text []byte) int {
	count := bytes.Count(text, []byte("\n"))
	if len(text) > 0 && !bytes.HasSuffix(text, []byte("\n")) {
		count++
	}
	return count
}

func plain(name string) string {
	return strings.ToLower(strings.ReplaceAll(strings.TrimPrefix(name, "r#"), "_", ""))
}

func goWords(dir string) (names map[string]bool, comments []string, err error) {
	names = map[string]bool{"main": true}
	err = filepath.WalkDir(dir, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".go" {
			return err
		}
		text, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		names[plain(strings.TrimSuffix(filepath.Base(path), ".go"))] = true
		names[plain(filepath.Base(filepath.Dir(path)))] = true
		set := token.NewFileSet()
		var s scanner.Scanner
		s.Init(set.AddFile(path, -1, len(text)), text, nil, scanner.ScanComments)
		for {
			_, kind, literal := s.Scan()
			switch kind {
			case token.EOF:
				return nil
			case token.IDENT:
				names[plain(literal)] = true
			case token.COMMENT:
				body, ok := strings.CutPrefix(literal, "//")
				if !ok {
					body = strings.TrimSuffix(strings.TrimPrefix(literal, "/*"), "*/")
				}
				for line := range strings.Lines(body) {
					if cleaned := strings.ReplaceAll(strings.TrimSpace(line), "\t", " "); cleaned != "" {
						comments = append(comments, cleaned)
					}
				}
			}
		}
	})
	return names, comments, err
}

func (t *translator) ownPackages(p program) ([]string, error) {
	if t.besideTheGo || t.standalone {
		return nil, nil
	}
	listed, err := run(command{dir: p.module, name: "go", args: []string{"list", "-deps", "-f", "{{with .Module}}{{if .Main}}{{$.ImportPath}} {{$.Dir}}{{end}}{{end}}", p.argument()}})
	if err != nil {
		return nil, err
	}
	packages := slices.DeleteFunc(strings.Split(string(listed), "\n"), func(line string) bool { return line == "" })
	if len(packages) < 2 {
		return nil, nil
	}
	translatedFrom, err := t.cratesByGoFolder()
	if err != nil {
		return nil, err
	}
	var own []string
	for _, line := range packages[:len(packages)-1] {
		path, folder, _ := strings.Cut(line, " ")
		found := translatedFrom[folder]
		if len(found) != 1 {
			return nil, fmt.Errorf("%d crates could be the program's package %s: %s", len(found), path, strings.Join(found, ", "))
		}
		own = append(own, found[0])
	}
	return own, nil
}

func (t *translator) cratesByGoFolder() (map[string][]string, error) {
	tables, err := filepath.Glob(filepath.Join(t.cache, "go", "*", "*.lines"))
	if err != nil {
		return nil, err
	}
	crates := map[string][]string{}
	for _, table := range tables {
		text, err := os.ReadFile(table)
		if errors.Is(err, fs.ErrNotExist) {
			continue
		} else if err != nil {
			return nil, err
		}
		goFile := firstGoFile.FindSubmatch(text)
		if goFile == nil {
			continue
		}
		folder, crate := string(goFile[1]), filepath.Dir(table)
		if !slices.Contains(crates[folder], crate) {
			crates[folder] = append(crates[folder], crate)
		}
	}
	return crates, nil
}

var firstGoFile = regexp.MustCompile(`(/[^\x00]*)/[^/\x00]+\.go`)
