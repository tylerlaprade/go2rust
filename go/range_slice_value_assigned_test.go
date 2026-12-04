package main

import (
	"strings"
	"testing"
)

// A range value of a slice type that the body assigns is a variable of its
// own, declared from the element; r := row copies row's header.
func TestRangeSliceValueAssignedInTheBody(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	batches := [][]int{{1}, {2}}
	for _, b := range batches {
		b = append(b, 0)
		fmt.Println(b)
	}
	for _, row := range batches {
		r := row
		fmt.Println(r)
	}
}
`)
	for _, want := range []string{
		"for __range_copy_b in ",
		"let mut b = Rc::new(RefCell::new(Some((*__range_copy_b).clone())));",
		"let mut r = Rc::new(RefCell::new(Some((*row).clone())));",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
