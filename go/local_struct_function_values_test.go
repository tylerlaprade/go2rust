package main

import (
	"strings"
	"testing"
)

// A function literal takes and returns a function-local struct type as the
// struct itself: the sort's comparison gets each element's clone, a call's
// result goes in a variable's cell, and a variable declared with the type
// is a cell (#594).
func TestFunctionLocalStructValuesMatchTheirFunctionLiterals(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "slices"

func main() {
	type local struct{ x int }
	ls := []local{{2}, {1}}
	slices.SortFunc(ls, func(a, b local) int { return a.x - b.x })
	g := func(l local) local { return l }
	w := g(ls[0])
	var q local = w
	_ = q
}
`)
	for _, want := range []string{
		"(*__cmp_fn)(__a.clone(), __b.clone())",
		"let mut w = Rc::new(RefCell::new(Some({",
		"let mut q: Rc<RefCell<Option<local>>> = ",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A conversion to a function-local struct type is not a call result: it
// is written as the same conversion to a package-level struct type is.
func TestFunctionLocalStructConversionIsNotACallResult(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type pkg struct{ x int }

func main() {
	type local struct{ x int }
	v := local{3}
	c := local(v)
	p := pkg{3}
	q := pkg(p)
	_, _ = c, q
}
`)
	rhs := func(name string) string {
		for _, line := range strings.Split(rust, "\n") {
			line = strings.TrimSpace(line)
			if prefix := "let mut " + name + " = "; strings.HasPrefix(line, prefix) {
				return strings.TrimPrefix(line, prefix)
			}
		}
		t.Fatalf("no declaration of %s:\n%s", name, rust)
		return ""
	}
	local, pkg := rhs("c"), rhs("q")
	if strings.ReplaceAll(local, "v.", "p.") != pkg {
		t.Fatalf("c := local(v) should be written as q := pkg(p) is, got\n%s\nand\n%s", local, pkg)
	}
}
