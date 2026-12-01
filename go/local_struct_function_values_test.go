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
