package main

import (
	"fmt"
	"go/types"
	"os"
	"path/filepath"
	"regexp"
	"slices"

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
func (t *translator) shapeCrate(path, text string, below map[string]string) (string, error) {
	dir := filepath.Join(t.cache, rules.CrateName(path))
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return "", err
	}
	deps := map[string]string{}
	for q, dep := range below {
		if regexp.MustCompile(`\b` + rules.CrateName(q) + `::`).MatchString(text) {
			deps[q] = dep
		}
	}
	c := &crate{name: rules.CrateName(path), rootFile: "lib.rs", deps: deps, native: text}
	c.manifest = cargoToml(dir, t.rt, []*crate{c}, []string{t.target})
	if other := t.crates[dir]; other != nil && other.native != text {
		return "", fmt.Errorf("the crate %s has two texts for %s", c.name, t.target)
	}
	t.crates[dir] = c
	return dir, nil
}
