package main

import (
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/plain"
	"go2rust/rules"
)

type plainOutcome struct {
	files        map[string]string
	overflows    bool
	panics       bool
	random       bool
	goNotice     bool
	goInput      bool
	localTime    bool
	secureRandom bool
	reason       string
	leftOut      []string
}

func plainProgram(translators []*translator) (plainOutcome, error) {
	targets := make([]string, len(translators))
	for i, t := range translators {
		targets[i] = t.target
	}
	outcomes := make([]plainOutcome, len(targets))
	first, err := translators[0].plainFiles()
	if err != nil || first.files == nil {
		return first, err
	}
	outcomes[0] = first
	if err := forEach(targets[1:], func(i int, _ string) (err error) {
		i++
		outcomes[i], err = translators[i].plainFiles()
		return err
	}); err != nil {
		return plainOutcome{}, err
	}
	for _, out := range outcomes[1:] {
		if out.files == nil {
			return plainOutcome{reason: out.reason}, nil
		}
		if first.secureRandom != out.secureRandom || first.localTime != out.localTime || first.random != out.random || first.goInput != out.goInput || first.goNotice != out.goNotice || !maps.Equal(first.files, out.files) {
			return plainOutcome{reason: "the program needs different Rust on different systems"}, nil
		}
		first.overflows = first.overflows || out.overflows
		first.panics = first.panics || out.panics
		for _, line := range out.leftOut {
			if !slices.Contains(first.leftOut, line) {
				first.leftOut = append(first.leftOut, line)
			}
		}
	}
	return first, nil
}

func (t *translator) plainFiles() (plainOutcome, error) {
	if _, err := t.loadProgram(); err != nil {
		return plainOutcome{}, err
	}
	own := map[string]*packages.Package{}
	packages.Visit(t.roots, func(p *packages.Package) bool {
		if !t.tree.module.holds(p) || len(p.GoFiles) == 0 {
			return false
		}
		own[p.PkgPath] = p
		return true
	}, nil)
	var pkgs []*packages.Package
	for _, path := range sortedPaths(own) {
		pkgs = append(pkgs, own[path])
	}
	if len(pkgs) == 0 {
		return plainOutcome{reason: "the package has no program"}, nil
	}
	result := plain.Emit(pkgs...)
	if len(result.Refusals) > 0 {
		reasons, err := t.refusalLines(result.Refusals)
		return plainOutcome{reason: strings.Join(reasons, "\n")}, err
	}
	leftOut, err := t.placed(result.LeftOut)
	if err != nil {
		return plainOutcome{}, err
	}
	if reason, err := t.changedGoSettings(pkgs); err != nil || reason != "" {
		return plainOutcome{reason: reason}, err
	}
	written := result.Helpers
	for _, file := range result.Files {
		for _, at := range slices.Sorted(maps.Keys(file.Comments)) {
			var above strings.Builder
			for _, group := range file.Comments[at] {
				c := goComment{lines: group.List}
				above.WriteString(ownLines(c.rust("//")))
			}
			mark := rules.CommentMark(at)
			file.Rust = strings.Replace(file.Rust, mark, above.String()+mark, 1)
		}
		text, err := withComments(file.Rust, file.Package.Fset, file.Source, t.parsedSource)
		if err != nil {
			return plainOutcome{}, err
		}
		name := file.Module + ".rs"
		if written[name] != "" {
			written[name] += "\n"
		}
		written[name] += text
	}
	return plainOutcome{files: written, overflows: result.Overflows, panics: result.Panics, random: result.Random, secureRandom: result.SecureRandom, goInput: result.GoInput, localTime: result.LocalTime, goNotice: result.GoNotice, leftOut: leftOut}, nil
}

func (t *translator) sourceName(file string) (string, error) {
	rel, err := filepath.Rel(t.tree.module.dir, withoutLinks(file))
	return filepath.ToSlash(rel), err
}

func (t *translator) placed(places []plain.Refusal) ([]string, error) {
	var lines []string
	for _, r := range places {
		if r.Position.Filename == "" {
			lines = append(lines, r.Reason)
			continue
		}
		file, err := t.sourceName(r.Position.Filename)
		if err != nil {
			return nil, err
		}
		lines = append(lines, fmt.Sprintf("%s:%d: %s", file, r.Position.Line, r.Reason))
	}
	return lines, nil
}

func (t *translator) refusalLines(places []plain.Refusal) ([]string, error) {
	type locations struct {
		files []string
		lines map[string][]string
	}
	grouped := map[string]*locations{}
	var reasons []string
	add := func(reason, file string, line int) {
		group := grouped[reason]
		if group == nil {
			group = &locations{lines: map[string][]string{}}
			grouped[reason] = group
			reasons = append(reasons, reason)
		}
		if file == "" {
			return
		}
		numbers := group.lines[file]
		if len(numbers) == 0 {
			group.files = append(group.files, file)
		}
		number := strconv.Itoa(line)
		if len(numbers) == 0 || numbers[len(numbers)-1] != number {
			group.lines[file] = append(numbers, number)
		}
	}
	names := map[string]string{}
	for _, r := range places {
		file := r.Position.Filename
		if file != "" && names[file] == "" {
			rel, err := t.sourceName(file)
			if err != nil {
				return nil, err
			}
			names[file] = rel
		}
		if len(r.NoRulesFor) == 0 {
			add(r.Reason, names[file], r.Position.Line)
		}
		for _, path := range r.NoRulesFor {
			add("no rules for "+path, names[file], r.Position.Line)
		}
	}
	for i, why := range reasons {
		group := grouped[why]
		if len(group.files) == 0 {
			continue
		}
		var files []string
		for _, file := range group.files {
			files = append(files, file+":"+strings.Join(group.lines[file], ","))
		}
		reasons[i] = strings.Join(files, ", ") + ": " + why
	}
	return reasons, nil
}

func (t *translator) changedGoSettings(pkgs []*packages.Package) (string, error) {
	for _, p := range pkgs {
		if !isCommand(p) {
			continue
		}
		linked, err := t.godebugOf(p)
		if err != nil {
			return "", err
		}
		if len(linked.chosen) > 0 {
			return "no rule covers a program that sets Go's own settings: " + strings.Join(linked.chosen, ", "), nil
		}
		changed, err := changedSettings(t.rt)
		if err != nil {
			return "", err
		}
		language := strings.TrimPrefix(languageOf(p), "go")
		if !maps.Equal(changed.before(linked.version), changed.before(minorVersion(language))) {
			settings := "the newest Go"
			if linked.version != "" {
				settings = "Go " + linked.version
			}
			return fmt.Sprintf("no rule covers a program whose settings are those of %s when its module is for Go %s", settings, language), nil
		}
	}
	return "", nil
}

const randomDependency = `fastrand = "2.5.0"`

const plainManifest = `[package]
name = %q
version = "0.1.0"
edition = "2024"
`

const overflowsAsGoDoes = `
[profile.dev]
overflow-checks = false
`

func (o *outputTree) finishPlain(formatter formatterProgram) error {
	if err := os.RemoveAll(o.top); err != nil {
		return err
	}
	var name string
	for _, name = range o.names {
	}
	written := map[string]string{
		"Cargo.toml": fmt.Sprintf(plainManifest, name),
		".gitignore": "/target/\n",
	}
	if _, library := o.plain.files["lib.rs"]; library {
		written["Cargo.toml"] += "autolib = false\n"
	}
	for file := range o.plain.files {
		if strings.HasPrefix(file, "bin/") {
			written["Cargo.toml"] += fmt.Sprintf("autobins = false\n\n[[bin]]\nname = %q\npath = \"src/main.rs\"\n", name)
			break
		}
	}
	if o.plain.goNotice {
		written["go-license.txt"] = string(goLicense)
	}
	var crates string
	if o.plain.localTime {
		crates += `chrono = { version = "0.4.46", default-features = false, features = ["clock"] }` + "\n"
	}
	if o.plain.random {
		crates += randomDependency + "\n"
	}
	if o.plain.secureRandom {
		crates += `getrandom = "0.4.4"` + "\n"
	}
	if o.plain.goInput {
		crates += "go_input = \"0.1.0\"\n"
	}
	if crates != "" {
		written["Cargo.toml"] += "\n[dependencies]\n" + crates
	}
	if lints := loweredLints(o.plain.overflows, o.plain.panics); lints != "" {
		written["Cargo.toml"] += "\n" + strings.TrimSuffix(lints, "\n")
	}
	if o.plain.overflows {
		written["Cargo.toml"] += overflowsAsGoDoes
	}
	for file, text := range o.plain.files {
		if formatter.path != "" {
			formatted, err := formatAroundLongTexts(text, func(text string) (string, error) {
				return formatText(formatter.path, filepath.Dir(o.top), text, []string{"--edition", "2024", "--config", "newline_style=Unix,use_field_init_shorthand=true"})
			})
			if err != nil {
				return err
			}
			text = formatted
		}
		written["src/"+file] = onOwnLines(text)
	}
	if fileAbove(o.top, "Cargo.toml") != "" {
		written["Cargo.toml"] += "\n[workspace]\n"
	}
	for file, text := range written {
		if err := writeBelow(o.top, file, []byte(text)); err != nil {
			return err
		}
	}
	return nil
}

func (o *outputTree) reportPlain(shown string) {
	omitted := map[string]bool{}
	for _, graph := range o.tests.graphs {
		for _, p := range graph {
			for _, file := range p.GoFiles {
				if strings.HasSuffix(file, "_test.go") {
					if rel, err := filepath.Rel(o.module.dir, withoutLinks(file)); err == nil && filepath.IsLocal(rel) {
						omitted[filepath.ToSlash(rel)] = true
					}
				}
			}
		}
	}
	for _, file := range slices.Sorted(maps.Keys(omitted)) {
		fmt.Printf("Go test left out: %s\n", file)
	}
	for _, line := range o.plain.leftOut {
		fmt.Printf("Go code left out: %s\n", line)
	}
	var crates []string
	if o.plain.localTime {
		crates = append(crates, "chrono for local time")
	}
	if o.plain.random {
		crates = append(crates, "fastrand for random numbers")
	}
	if o.plain.secureRandom {
		crates = append(crates, "getrandom for secure random numbers")
	}
	if o.plain.goInput {
		crates = append(crates, "go_input to read typed input as Go does")
	}
	libraries := "It uses nothing but Rust's own library."
	if len(crates) > 0 {
		libraries = "It uses " + strings.Join(crates, " and ") + "."
	}
	fmt.Printf("Wrote %s to %s. %s\nTo run it: cd %s && cargo run\n", strings.TrimSpace(o.module.path), shown, libraries, shown)
}
