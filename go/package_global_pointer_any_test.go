package main

import (
	"strings"
	"testing"
)

// A package-level pointer's cell holds the pointer: putting it into an
// interface boxes the pointer, and *p of a defined slice or array reads
// the newtype through the pointer (#538, package_pointers_in_interfaces).
func TestPackageLevelPointerIsReadThroughItsCell(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type gauge int

type items []int

var current *gauge

var shown *items

func main() {
	g := gauge(4)
	current = &g
	var x any = current
	its := items{1}
	shown = &its
	fmt.Println(x, len(*shown))
}
`)
	for _, want := range []string{
		"Box::new({ let __global_ptr = (*current_1.borrow().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any>",
		"let __named_slice = (*{ let __global_ptr = (*shown.borrow().as_ref().unwrap()).clone(); __global_ptr }.borrow().as_ref().unwrap()).0.clone();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
