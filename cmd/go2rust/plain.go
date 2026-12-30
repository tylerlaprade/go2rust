package main

import (
	"fmt"
	"maps"
	"os"
	"path/filepath"

	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/plain"
)

type plainOutcome struct {
	files     map[string]string
	overflows bool
	changed   bool
	reason    string
}

func plainProgram(translators []*translator, tree *outputTree) (plainOutcome, error) {
	if len(tree.own) != 1 || len(tree.names) != 1 || !tree.tests.none() {
		return plainOutcome{reason: "the translation covers more than one package or includes Go tests"}, nil
	}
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
			return plainOutcome{changed: true, reason: out.reason}, nil
		}
		if !maps.Equal(first.files, out.files) {
			return plainOutcome{changed: true, reason: "the program needs different Rust on different systems"}, nil
		}
		first.overflows = first.overflows || out.overflows
	}
	return first, nil
}

func (t *translator) plainFiles() (plainOutcome, error) {
	if err := t.load(); err != nil {
		return plainOutcome{}, err
	}
	for _, p := range t.roots {
		if _, adapter := t.adapters[p.PkgPath]; !adapter {
			return t.plainPackage(p)
		}
	}
	return plainOutcome{reason: "the package has no program"}, nil
}

func (t *translator) plainPackage(p *packages.Package) (plainOutcome, error) {
	modules := make([]string, len(p.Syntax))
	for i := range p.Syntax {
		modules[i] = moduleName(p.CompiledGoFiles[i])
	}
	result := plain.Emit(p, modules)
	if len(result.Refusals) > 0 {
		var reasons []string
		for _, r := range result.Refusals {
			reasons = append(reasons, r.String())
		}
		return plainOutcome{reason: strings.Join(reasons, "\n")}, nil
	}
	written := map[string]string{}
	for i, file := range result.Files {
		text, err := withComments(file.Rust, p.Fset, p.Syntax[i], t.parsedSource)
		if err != nil {
			return plainOutcome{}, err
		}
		name := file.Module + ".rs"
		if file.Main {
			name = "main.rs"
		}
		written[name] = text
	}
	return plainOutcome{files: written, overflows: result.Overflows}, nil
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
