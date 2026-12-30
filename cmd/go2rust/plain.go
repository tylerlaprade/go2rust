package main

import (
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/plain"
)

type plainOutcome struct {
	files     map[string]string
	overflows bool
	changed   bool
}

func plainProgram(translators []*translator, tree *outputTree) (plainOutcome, error) {
	if len(tree.own) != 1 || len(tree.names) != 1 || !tree.tests.none() {
		return plainOutcome{}, nil
	}
	targets := make([]string, len(translators))
	for i, t := range translators {
		targets[i] = t.target
	}
	written := make([]map[string]string, len(translators))
	overflows := make([]bool, len(translators))
	first, overflow, err := translators[0].plainFiles()
	if err != nil || first == nil {
		return plainOutcome{}, err
	}
	written[0], overflows[0] = first, overflow
	if err := forEach(targets[1:], func(i int, _ string) (err error) {
		i++
		written[i], overflows[i], err = translators[i].plainFiles()
		return err
	}); err != nil {
		return plainOutcome{changed: true}, err
	}
	for _, files := range written {
		if files == nil || !maps.Equal(files, written[0]) {
			return plainOutcome{changed: true}, nil
		}
	}
	return plainOutcome{files: written[0], overflows: slices.Contains(overflows, true)}, nil
}

func (t *translator) plainFiles() (map[string]string, bool, error) {
	if err := t.load(); err != nil {
		return nil, false, err
	}
	for _, p := range t.roots {
		if _, adapter := t.adapters[p.PkgPath]; !adapter {
			return t.plainPackage(p)
		}
	}
	return nil, false, nil
}

func (t *translator) plainPackage(p *packages.Package) (map[string]string, bool, error) {
	modules := make([]string, len(p.Syntax))
	for i := range p.Syntax {
		modules[i] = moduleName(p.CompiledGoFiles[i])
	}
	result := plain.Emit(p, modules)
	if len(result.Refusals) > 0 {
		return nil, false, nil
	}
	written := map[string]string{}
	for i, file := range result.Files {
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
	return written, result.Overflows, nil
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
	if o.overflows {
		written["Cargo.toml"] += overflowsAsGoDoes
	}
	for file, text := range o.plain {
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
