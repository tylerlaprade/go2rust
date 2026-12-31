package main

import (
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/facts"
	"go2rust/order"
	"go2rust/plain"
	"go2rust/rules"
)

type plainOutcome struct {
	files     map[string]string
	overflows bool
	panics    bool
	changed   bool
}

func plainProgram(translators []*translator, tree *outputTree) (plainOutcome, error) {
	if len(tree.own) != 1 || len(tree.names) != 1 || !tree.tests.none() {
		return plainOutcome{}, nil
	}
	programs := make([]*packages.Package, len(translators))
	for i, t := range translators[:1] {
		p, whys := t.plainCheck()
		if p == nil || len(whys) > 0 {
			return plainOutcome{}, nil
		}
		programs[i] = p
	}
	targets := make([]string, len(translators))
	for i, t := range translators {
		targets[i] = t.target
	}
	refused := make([]bool, len(translators))
	if err := forEach(targets[1:], func(i int, _ string) error {
		p, whys := translators[i+1].plainCheck()
		programs[i+1] = p
		refused[i+1] = p == nil || len(whys) > 0
		return nil
	}); err != nil {
		return plainOutcome{}, err
	}
	if slices.Contains(refused, true) {
		return plainOutcome{}, nil
	}
	written := make([]map[string]string, len(translators))
	overflows := make([]bool, len(translators))
	panics := slices.ContainsFunc(programs, plain.DividesOrIndexes)
	if err := forEach(targets, func(i int, _ string) (err error) {
		written[i], overflows[i], err = translators[i].plainFiles(programs[i])
		return err
	}); err != nil {
		return plainOutcome{changed: true}, err
	}
	for _, files := range written {
		if files == nil || !maps.Equal(files, written[0]) {
			return plainOutcome{changed: true}, nil
		}
	}
	return plainOutcome{files: written[0], overflows: slices.Contains(overflows, true), panics: panics}, nil
}

func (t *translator) plainCheck() (*packages.Package, []string) {
	pkgs, err := t.loadProgram()
	if err != nil {
		return nil, nil
	}
	for _, p := range pkgs {
		if _, adapter := t.adapters[p.PkgPath]; !adapter {
			return p, plain.Check(p)
		}
	}
	return nil, nil
}

func (t *translator) plainFiles(p *packages.Package) (written map[string]string, overflows bool, err error) {
	order.Package(p.TypesInfo, p.Types, p.Syntax)
	e := rules.New(facts.Compute(p.TypesInfo, p.Syntax), p.Types)
	names := map[string]bool{}
	for id := range p.TypesInfo.Defs {
		names[id.Name] = true
	}
	files := make([]plain.File, len(p.Syntax))
	for i, file := range p.Syntax {
		files[i].Module = moduleName(p.CompiledGoFiles[i])
		files[i].Rust, _ = e.MarkedFile(file)
		main := p.Types.Scope().Lookup("main").Pos()
		files[i].Main = file.FileStart <= main && main < file.FileEnd
	}
	overflows, left := plain.Swap(files, names)
	if left != "" {
		return nil, false, nil
	}
	written = map[string]string{}
	for i, file := range files {
		text, err := withComments(file.Rust, p.Fset, p.Syntax[i], t.parsedSource)
		if err != nil {
			return nil, false, err
		}
		name := file.Module + ".rs"
		if file.Main {
			name = "main.rs"
		}
		written[name] = text
	}
	return written, overflows, nil
}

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
	if lints := loweredLints(o.plain.overflows, o.plain.panics); lints != "" {
		written["Cargo.toml"] += "\n" + strings.TrimSuffix(lints, "\n")
	}
	if o.plain.overflows {
		written["Cargo.toml"] += overflowsAsGoDoes
	}
	for file, text := range o.plain.files {
		if formatter.path != "" {
			formatted, err := formatText(formatter.path, filepath.Dir(o.top), text, []string{"--edition", "2024", "--config", "newline_style=Unix"})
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
	fmt.Printf("Wrote %s to %s. It uses nothing but Rust's own library.\nTo run it: cd %s && cargo run\n", strings.TrimSpace(o.module.path), shown, shown)
}
