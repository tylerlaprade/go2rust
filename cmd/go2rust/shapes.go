package main

import (
	"cmp"
	"fmt"
	"go/types"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

// shapes finds where each shape a package uses is declared, so that one
// Go type is one Rust type whichever packages write it: the shapes its own
// crate declares, the module that holds each other one by its name, and
// the text of the crates made for those that no package declares, by
// path.
func (t *translator) shapes(p *types.Package) (own []types.Type, modules, crates map[string]string) {
	modules, crates = map[string]string{}, map[string]string{}
	for _, shape := range rules.UsedShapes(t.infos[p], p) {
		name, home := rules.ShapeName(shape), rules.ShapeHome(shape)
		switch {
		case slices.Contains(rules.NativeShapes(), name):
			modules[name] = "gort::native::shapes"
		case home == p:
			own = append(own, shape)
		case home != nil && t.usesShape(home, name):
			modules[name] = rules.CrateName(home.Path())
		default:
			path, text := rules.ShapeCrate(shape)
			modules[name], crates[path] = rules.CrateName(path), text
		}
	}
	return own, modules, crates
}

func (t *translator) usesShape(p *types.Package, name string) bool {
	return slices.ContainsFunc(rules.UsedShapes(t.infos[p], p), func(shape types.Type) bool { return rules.ShapeName(shape) == name })
}

// shapeCrate writes the crate of an unnamed type, which depends on the
// packages below its user that its text names.
func (t *translator) shapeCrate(user *packages.Package, path, text string, below map[string]string) (string, error) {
	dir, name := t.dir(path), rules.CrateName(path)
	deps := namedCrates(below, text)
	for _, dep := range deps {
		if t.tree != nil && within(dep, t.tree.testsFolder()) {
			name = rules.TestCrateName(path, packageIDFor(path, cmp.Or(user.ForTest, strings.TrimSuffix(user.PkgPath, ".test"))))
			dir = filepath.Join(t.tree.testsFolder(), name)
		}
	}
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return "", err
	}
	c := &crate{name: name, rootFile: "lib.rs", deps: deps, native: text}
	c.manifest = t.manifest(dir, []*crate{c}, []string{t.target}, []string{t.target})
	if other := t.crates[dir]; other != nil && other.native != text {
		return "", fmt.Errorf("the crate %s has two texts for %s", c.name, t.target)
	}
	t.crates[dir] = c
	return dir, nil
}

var crateWord = regexp.MustCompile(`\bgo_\w+\b`)

func namedCrates(below map[string]string, texts ...string) map[string]string {
	names := map[string]bool{}
	for _, text := range texts {
		for _, name := range crateWord.FindAllString(text, -1) {
			names[name] = true
		}
	}
	deps := map[string]string{}
	for path, dir := range below {
		if names[rules.CrateName(path)] {
			deps[path] = dir
		}
	}
	return deps
}
