package main

import (
	"fmt"
	"io/fs"
	"path/filepath"
	"regexp"
	"strings"
	"sync"

	"golang.org/x/tools/go/packages"

	"go2rust/facts"
	"go2rust/order"
	"go2rust/plain"
	"go2rust/rules"
)

const plainManifest = `[package]
name = %q
version = "0.1.0"
edition = "2024"
`

const plainWrapping = "\n[profile.dev]\noverflow-checks = false\n"

var markLine = regexp.MustCompile("(?m)^(?:/\\*\x01[^*]*\\*/)+\n")

func plainProgram(srcDir string, m module) (map[string]string, error) {
	folder := srcDir
	if m.whole {
		folder = m.dir
	}
	alone, err := oneGoFile(folder, m.whole)
	if err != nil || !alone {
		return nil, err
	}
	if err := useRelease(srcDir); err != nil {
		return nil, err
	}
	build, err := buildFlagsIn(srcDir)
	if err != nil {
		return nil, err
	}
	var parsed sync.Map
	mode := packages.NeedName | packages.NeedFiles | packages.NeedCompiledGoFiles | packages.NeedImports | packages.NeedTypes | packages.NeedTypesSizes | packages.NeedSyntax | packages.NeedTypesInfo | packages.NeedModule
	pkgs, err := load(mode, srcDir, everyTarget[0], build, []string{"."}, &parsed)
	if err != nil {
		return nil, err
	}
	if len(pkgs) != 1 || len(pkgs[0].Errors) > 0 || len(pkgs[0].Syntax) != 1 || !isCommand(pkgs[0]) {
		return nil, nil
	}
	p := pkgs[0]
	file := p.Syntax[0]
	if plain.Needs(p.Fset, p.TypesInfo, file) != "" {
		return nil, nil
	}
	wraps := plain.Wraps(p.TypesInfo, file)
	order.Package(p.TypesInfo, p.Types, p.Syntax)
	plain.Print(p.TypesInfo, file)
	source := func(name string) ([]byte, bool) {
		held, _ := parsed.Load(name)
		text, read := held.([]byte)
		return text, read
	}
	text, err := withComments(rules.New(facts.Compute(p.TypesInfo, p.Syntax), p.Types).PlainProgram(file), p.Fset, file, source)
	if err != nil {
		return nil, err
	}
	text = anyMark.ReplaceAllString(markLine.ReplaceAllString(text, ""), "")
	if formatter := rustFormatter(); formatter.path != "" {
		if text, err = formatText(formatter.path, srcDir, text, []string{"--edition", "2024", "--config", "newline_style=Unix"}); err != nil {
			return nil, err
		}
	}
	text = onOwnLines(text)
	names := outputTree{names: map[string]string{}}
	names.nameCommands(map[string]bool{p.PkgPath: true})
	manifest := fmt.Sprintf(plainManifest, names.names[p.PkgPath])
	if wraps {
		manifest += plainWrapping
	}
	return map[string]string{"Cargo.toml": manifest, "src/main.rs": text, ".gitignore": "/target/\n"}, nil
}

func oneGoFile(folder string, below bool) (bool, error) {
	found := 0
	err := filepath.WalkDir(folder, func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if d.IsDir() {
			if path != folder && !below {
				return fs.SkipDir
			}
			return nil
		}
		if strings.HasSuffix(d.Name(), ".go") {
			found++
			if strings.Contains(d.Name(), "_") || strings.HasPrefix(d.Name(), ".") {
				found++
			}
		}
		return nil
	})
	return found == 1, err
}

func installPlain(files map[string]string, dir string) error {
	for _, name := range sortedPaths(files) {
		if err := writeBelow(dir, name, []byte(files[name])); err != nil {
			return err
		}
	}
	return nil
}
