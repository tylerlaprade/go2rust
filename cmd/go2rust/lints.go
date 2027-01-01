package main

import "golang.org/x/tools/go/packages"

const (
	overflowsWarn = "arithmetic_overflow = \"warn\"\n"
	panicsWarn    = "unconditional_panic = \"warn\"\n"
)

func (t *translator) owns(p *packages.Package) bool {
	switch {
	case isTestMain(p):
		return true
	case t.tree != nil:
		return t.tree.module.holds(p)
	}
	return p.Module != nil && p.Module.Main
}

func loweredLints(overflows, panics bool) string {
	var lints string
	if overflows {
		lints += overflowsWarn
	}
	if panics {
		lints += panicsWarn
	}
	if lints == "" {
		return ""
	}
	return "[lints.rust]\n" + lints + "\n"
}
