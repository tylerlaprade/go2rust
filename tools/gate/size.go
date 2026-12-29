package main

import (
	"bytes"
	"crypto/sha256"
	"encoding/json"
	"errors"
	"fmt"
	"go/scanner"
	"go/token"
	"io/fs"
	"maps"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
)

type size struct {
	standalone                                   *size
	toml, metadata, vendorBytes                  int
	tokens, literals, lines, data, manifestLines int
	fromMacros, literalsFromMacros               int
	text                                         [sha256.Size]byte
	names, comments, missing                     []string
	crates, libraryLines, explainedLines         int
	onlyWhatItUses                               bool
	links                                        []string
}

type growth struct {
	what    string
	was, is int
	added   []string
	excused bool
}

func (s size) growthFrom(before size) []growth {
	var grown []growth
	for _, g := range []growth{
		{what: "tokens", was: before.tokens, is: s.tokens},
		{what: "tokens with the library's macros written out", was: before.tokens + before.fromMacros, is: s.tokens + s.fromMacros, excused: s.text == before.text},
		{what: "bytes of literals", was: before.literals, is: s.literals},
		{what: "bytes of literals with the library's macros written out", was: before.literals + before.literalsFromMacros, is: s.literals + s.literalsFromMacros, excused: s.text == before.text},
		{what: "lines", was: before.lines, is: s.lines},
		{what: "bytes of data", was: before.data, is: s.data},
		{what: "bytes of TOML", was: before.toml, is: s.toml},
		{what: "lines of Cargo.toml", was: before.manifestLines, is: s.manifestLines},
		{what: "names that aren't in its Go", was: len(before.names), is: len(s.names), added: added(before.names, s.names)},
		{what: "comments that aren't in its Go", was: len(before.comments), is: len(s.comments), added: added(before.comments, s.comments)},
	} {
		if g.is > g.was && !g.excused {
			grown = append(grown, g)
		}
	}
	if lost := added(before.missing, s.missing); len(lost) > 0 {
		grown = append(grown, growth{what: "lost Go comments", is: len(lost), added: lost})
	}
	if s.onlyWhatItUses && s.libraryLines > before.libraryLines+s.explainedLines {
		what := "library lines"
		if s.explainedLines > 0 {
			what = fmt.Sprintf("library lines where %s explains %d more", libraryLinesNamed, s.explainedLines)
		}
		grown = append(grown, growth{what: what, was: before.libraryLines, is: s.libraryLines})
	}
	if before.crates == 0 && s.crates > 0 {
		grown = append(grown, growth{what: "crates, where it needed none", is: s.crates})
	}
	if len(before.links) == 0 && len(s.links) > 0 {
		grown = append(grown, growth{what: "C libraries, where it needed none", is: len(s.links), added: s.links})
	}
	if before.standalone != nil && s.standalone != nil {
		for _, change := range s.standalone.growthFrom(*before.standalone) {
			change.what += " in the standalone output"
			grown = append(grown, change)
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

type compiled struct {
	program string
	links   []string
	read    []string
	expands []string
	own     []string
}

func (g *gate) compile(t *translator, p program, profile string) (compiled, error) {
	var c compiled
	var err error
	if c.own, err = t.ownPackages(p); err != nil {
		return c, err
	}
	for _, dir := range c.own {
		if err := g.compileCrate(t, p, dir, profile, &c); err != nil {
			return c, err
		}
	}
	return c, g.compileCrate(t, p, t.output(p), profile, &c)
}

func (g *gate) compileCrate(t *translator, p program, dir, profile string, c *compiled) error {
	crate, err := crateName(dir)
	if err != nil {
		return err
	}
	args := []string{"rustc", "--quiet", "--profile", profile, "--jobs", strconv.Itoa(g.jobs), "--message-format=json"}
	if dir != t.output(p) {
		args = append(args, "--package", crate, "--lib")
	}
	out, err := run(command{
		dir:  t.output(p),
		env:  []string{"CARGO_TARGET_DIR=" + t.target, "CARGO_INCREMENTAL=0", "RUSTC_BOOTSTRAP=" + crate},
		name: "cargo", args: append(args, "--", "-Ztrace-macros"),
	})
	if err != nil {
		if complaints := errorsIn(out); complaints != "" {
			return &rejected{complaints, err}
		}
		return fmt.Errorf("Cargo could not check %s: %w", crate, err)
	}
	for line := range bytes.Lines(out) {
		var message struct {
			Reason     string
			Executable string
			LinkedLibs []string `json:"linked_libs"`
			Message    struct {
				Message  string
				Children []struct{ Message string }
			}
		}
		if err := json.Unmarshal(line, &message); err != nil {
			return err
		}
		for _, library := range message.LinkedLibs {
			if !slices.Contains(c.links, library) {
				c.links = append(c.links, library)
			}
		}
		if message.Executable != "" {
			c.program = message.Executable
		}
		if message.Message.Message == "trace_macro" {
			for _, step := range message.Message.Children {
				c.expands = append(c.expands, step.Message)
			}
		}
	}
	read, err := t.filesRead(crate)
	for _, file := range read {
		if !filepath.IsAbs(file) {
			file = filepath.Join(t.output(p), file)
		}
		c.read = append(c.read, file)
	}
	return err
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

var crateLine = regexp.MustCompile(`(?m)^name = "([^"]+)"`)

func crateName(dir string) (string, error) {
	manifest, err := os.ReadFile(filepath.Join(dir, "Cargo.toml"))
	if err != nil {
		return "", err
	}
	named := crateLine.FindSubmatch(manifest)
	if named == nil {
		return "", fmt.Errorf("%s names no crate", filepath.Join(dir, "Cargo.toml"))
	}
	return strings.ReplaceAll(string(named[1]), "-", "_"), nil
}

func (t *translator) filesRead(crate string) ([]string, error) {
	var newest string
	var written int64
	for _, pattern := range []string{"debug/deps/" + crate + "-*.d", "debug/build/" + crate + "/*/out/" + crate + "*.d"} {
		found, err := filepath.Glob(filepath.Join(t.target, filepath.FromSlash(pattern)))
		if err != nil {
			return nil, err
		}
		for _, file := range found {
			info, err := os.Stat(file)
			if err != nil {
				return nil, err
			}
			if at := info.ModTime().UnixNano(); at > written {
				newest, written = file, at
			}
		}
	}
	if newest == "" {
		return nil, fmt.Errorf("the compiler left no list of the files it read for %s", crate)
	}
	text, err := os.ReadFile(newest)
	if err != nil {
		return nil, err
	}
	var read []string
	for line := range strings.Lines(string(text)) {
		if file, ok := strings.CutSuffix(strings.TrimRight(line, "\r\n"), ":"); ok && !strings.HasPrefix(line, "#") {
			read = append(read, strings.ReplaceAll(file, `\ `, " "))
		}
	}
	return read, nil
}

func (g *gate) measure(t *translator, p program, c compiled) (size, error) {
	s, err := g.countFiles(t, p, t.output(p), c)
	if err != nil {
		return s, err
	}
	s.links = c.links
	if s.crates, s.libraryLines, err = t.library(p); err != nil || !t.standalone {
		return s, err
	}
	plain, err := g.countFiles(t, p, filepath.Join(t.whole(), p.name), compiled{})
	s.standalone = &plain
	if t.countsWhatIsUsed || s.crates == 0 {
		s.onlyWhatItUses, s.explainedLines = true, t.explainedLines
		s.libraryLines = plain.libraryLines
	}
	return s, err
}

func (g *gate) countFiles(t *translator, p program, out string, c compiled) (size, error) {
	var s size
	standalone := out != t.output(p)
	var includes []string
	sources := map[string]bool{}
	for _, file := range c.read {
		sources[filepath.Clean(file)] = true
	}
	for _, dir := range slices.Concat(c.own, []string{out}) {
		err := filepath.WalkDir(dir, func(path string, entry fs.DirEntry, err error) error {
			if err != nil || entry.IsDir() || !standalone && dir == out && t.isTheTranslatorsOwn(path) {
				return err
			}
			switch {
			case standalone || filepath.Ext(path) == ".rs":
				sources[path] = true
			case filepath.Ext(path) == ".toml":
				text, err := os.ReadFile(path)
				s.manifestLines += lines(text)
				return err
			}
			return nil
		})
		if err != nil {
			return s, err
		}
	}
	var args []string
	all := sha256.New()
	for _, file := range slices.Sorted(maps.Keys(sources)) {
		text, err := os.ReadFile(file)
		if err != nil {
			return s, err
		}
		if filepath.Base(file) == ".go2rust-files" || strings.HasSuffix(file, ".lines") {
			s.metadata += len(text)
			continue
		}
		if filepath.Ext(file) == ".rs" && (bytes.Contains(text, []byte("include")) || bytes.Contains(text, []byte("path"))) {
			includes = append(includes, file)
		}
		if standalone {
			vendor := strings.HasPrefix(file, filepath.Join(out, "vendor")+string(filepath.Separator))
			if vendor {
				s.vendorBytes += len(text)
			}
			switch filepath.Ext(file) {
			case ".rs":
				if vendor {
					s.libraryLines += lines(text)
					continue
				}
			case ".toml":
				if !vendor {
					s.toml += len(text)
					s.manifestLines += lines(text)
				}
				continue
			default:
				s.data += len(text)
				continue
			}
		}
		if isText(text) {
			s.lines += lines(text)
		}
		fmt.Fprintf(all, "%d\n%s", len(text), text)
		args = append(args, file)
	}
	copy(s.text[:], all.Sum(nil))
	expansions, err := t.expansions(c.expands)
	if err != nil {
		return s, err
	}
	expanded := filepath.Join(t.outputs, "expanded.rs")
	if err := os.WriteFile(expanded, []byte(expansions), 0o644); err != nil {
		return s, err
	}
	goNames, goComments, err := goWords(p.source())
	if err != nil {
		return s, err
	}
	for i, files := range [][]string{args, {expanded}} {
		counted, err := run(command{name: g.counter, args: files})
		if err != nil {
			return s, err
		}
		for line := range strings.Lines(string(counted)) {
			kind, value, _ := strings.Cut(strings.TrimRight(line, "\n"), "\t")
			switch kind {
			case "tokens", "literals", "data":
				n, err := strconv.Atoi(value)
				if err != nil {
					return s, err
				}
				switch {
				case kind == "data":
					s.data += n
				case kind == "literals" && i == 0:
					s.literals += n
				case kind == "literals":
					s.literalsFromMacros += n
				case i == 0:
					s.tokens += n
				default:
					s.fromMacros += n
				}
			case "name":
				if i == 0 && !goNames[plain(value)] {
					s.names = append(s.names, value)
				}
			case "comment":
				if i == 0 {
					s.comments = append(s.comments, strings.TrimSpace(value))
				}
			default:
				return s, fmt.Errorf("the counter printed %q", line)
			}
		}
	}
	slices.Sort(s.names)
	s.missing, s.comments = absent(goComments, s.comments), absent(s.comments, goComments)
	slices.Sort(s.comments)
	if len(includes) != 0 {
		_, err = run(command{name: g.counter, args: append([]string{"--includes"}, includes...)})
	}
	return s, err
}

func isText(text []byte) bool { return !bytes.Contains(text, []byte{0}) }

func lines(text []byte) int {
	count := bytes.Count(text, []byte("\n"))
	if len(text) > 0 && !bytes.HasSuffix(text, []byte("\n")) {
		count++
	}
	return count
}

var (
	macroDefined = regexp.MustCompile(`macro_rules!\s*(\w+)`)
	expanding    = regexp.MustCompile("(?s)^expanding `(\\w+)!")
	expandedTo   = regexp.MustCompile("(?s)^to `(.*)`$")
)

func (t *translator) expansions(steps []string) (string, error) {
	if len(steps) == 0 {
		return "", nil
	}
	library := map[string]bool{}
	err := filepath.WalkDir(t.runtime, func(path string, entry fs.DirEntry, err error) error {
		if errors.Is(err, fs.ErrNotExist) {
			return nil
		}
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".rs" {
			return err
		}
		text, err := os.ReadFile(path)
		for _, defined := range macroDefined.FindAllSubmatch(text, -1) {
			library[string(defined[1])] = true
		}
		return err
	})
	if err != nil {
		return "", err
	}
	var all strings.Builder
	var macro string
	for _, step := range steps {
		if called := expanding.FindStringSubmatch(step); called != nil {
			macro = called[1]
		} else if to := expandedTo.FindStringSubmatch(step); to != nil && library[macro] {
			all.WriteString(to[1])
			all.WriteString("\n")
		}
	}
	return all.String(), nil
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
	if t.besideTheGo {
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

func (t *translator) library(p program) (crates, libraryLines int, err error) {
	listed, err := run(command{dir: t.output(p), name: "cargo", args: []string{"metadata", "--format-version", "1"}})
	if err != nil {
		return 0, 0, err
	}
	var all struct {
		Packages []struct {
			ID           string
			Source       *string
			ManifestPath string `json:"manifest_path"`
		}
		Resolve struct{ Root string }
	}
	if err := json.Unmarshal(listed, &all); err != nil {
		return 0, 0, err
	}
	for _, crate := range all.Packages {
		if crate.ID == all.Resolve.Root {
			continue
		}
		crates++
		if crate.Source != nil {
			continue
		}
		n, err := t.linesOf(filepath.Dir(crate.ManifestPath))
		if err != nil {
			return 0, 0, err
		}
		libraryLines += n
	}
	return crates, libraryLines, nil
}

func (t *translator) linesOf(crate string) (int, error) {
	total := 0
	return total, filepath.WalkDir(crate, func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			if _, err := os.Stat(filepath.Join(path, "Cargo.toml")); err == nil && path != crate {
				return fs.SkipDir
			}
			return nil
		}
		if filepath.Ext(path) != ".rs" {
			return nil
		}
		text, err := os.ReadFile(path)
		total += lines(text)
		return err
	})
}
