package main

import (
	"strings"
	"testing"
)

// TestAnyEqualityComparesBoxedStructs checks that comparing interface
// values compares a boxed struct with its Go equality and a boxed pointer
// by address (#423): go_any_values_eq gets an arm for each, and a struct
// the package compares only through interfaces still gets PartialEq.
func TestAnyEqualityComparesBoxedStructs(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Pkg struct{ n int }

type Node struct{ v int }

func main() {
	var p any = Pkg{5}
	var q any = Pkg{5}
	n := &Node{1}
	var a, b any = n, n
	fmt.Println(p == q, a == b)
}
`)
	if !strings.Contains(rust, "left.downcast_ref::<Pkg>() { return right.downcast_ref::<Pkg>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }") {
		t.Fatalf("a boxed Pkg should compare with its equality:\n%s", rust)
	}
	if !strings.Contains(rust, "Rc::ptr_eq(v, r)") {
		t.Fatalf("a boxed *Node should compare by address:\n%s", rust)
	}
	if !strings.Contains(rust, "#[derive(Debug, Clone, PartialEq)]\npub struct Pkg") {
		t.Fatalf("Pkg should get PartialEq for the interface comparison:\n%s", rust)
	}
}

// TestAnyEqualityWithoutBoxedStructsWritesNoProbe checks that a program
// comparing only basic values in interfaces gets no GoAnyEqProbe.
func TestAnyEqualityWithoutBoxedStructsWritesNoProbe(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	var p any = 5
	var q any = "x"
	fmt.Println(p == q)
}
`)
	if !strings.Contains(rust, "fn go_any_values_eq(") {
		t.Fatalf("the comparison should use go_any_values_eq:\n%s", rust)
	}
	if strings.Contains(rust, "GoAnyEqProbe") {
		t.Fatalf("no arm uses GoAnyEqProbe, so it should not be written:\n%s", rust)
	}
}
