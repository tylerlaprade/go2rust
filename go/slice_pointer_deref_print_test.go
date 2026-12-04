package main

import (
	"strings"
	"testing"
)

// *p of a *[]T is a bare copy of the slice: Println prints it as one, and
// an interface holds it in a cell of its own, as it holds a slice.
func TestSlicePointerDereferencePrintsAndBoxes(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	nums := []int{3, 1}
	np := &nums
	var x any = *np
	fmt.Println(*np, x)
}
`)
	for _, want := range []string{
		"format_slice_values(&{ let __v = (*np.borrow().as_ref().unwrap()).clone(); __v })",
		"Box::new(Rc::new(RefCell::new(Some({ let __v = (*np.borrow().as_ref().unwrap()).clone(); __v })))) as Box<dyn Any>",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
