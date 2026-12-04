package main

import (
	"strings"
	"testing"
)

// &[]int{1} is the cell of a new slice variable, as &xs is xs's cell, and
// *p == nil for p a *[]T asks whether that cell holds a nil slice.
func TestPointerToSliceLiteral(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	a := &[]int{12}
	fmt.Println((*a)[0], *a == nil)
}
`)
	for _, want := range []string{
		"let mut a = Rc::new(RefCell::new(Some(vec![12i64])));",
		"(*a.borrow()).as_ref().map_or(true, |__slice| __slice.is_nil())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
