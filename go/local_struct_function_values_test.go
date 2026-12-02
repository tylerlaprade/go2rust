package main

import (
	"strings"
	"testing"
)

// A function literal takes and returns a function-local struct type as the
// struct itself: the sort's comparison gets a copy of each element, a call's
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
		"(*__cmp_fn)(__a.__go_value_clone(), __b.__go_value_clone())",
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

// A generic function whose Rust stays generic returns its type parameter's
// value in a cell, a function-local struct's too, so the result is not
// wrapped again (review on #606).
func TestGenericResultOfAFunctionLocalStructIsNotWrappedAgain(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func Id[T any](v T) T { return v }

func main() {
	type local struct{ x int }
	v := local{3}
	w := Id(v)
	_ = w
}
`)
	if !strings.Contains(rust, "let mut w = id::<local>(") {
		t.Fatalf("Id's result is already a cell:\n%s", rust)
	}
}

// A sort's comparison gets what its declared parameters take: a generic
// function's T takes a cell whatever the sort's elements are, and only a
// function whose parameter is the local struct takes the struct (review on
// #606).
func TestSortComparisonArgumentsFollowTheComparisonsParameters(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "slices"

func compare[T any](a, b T) int { return 0 }

func main() {
	type pair struct{ a int }
	xs := []pair{{2}, {1}}
	slices.SortFunc(xs, compare)
	slices.SortFunc(xs, func(x, y pair) int { return x.a - y.a })
}
`)
	for _, want := range []string{
		"compare(Rc::new(RefCell::new(Some(__a.clone()))), Rc::new(RefCell::new(Some(__b.clone()))))",
		"(*__cmp_fn)(__a.__go_value_clone(), __b.__go_value_clone())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("want %q in\n%s", want, rust)
		}
	}
}
