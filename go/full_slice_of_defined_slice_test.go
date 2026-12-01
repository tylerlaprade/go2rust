package main

import (
	"strings"
	"testing"
)

// l[:1:1] of a defined slice type slices the handle its newtype holds,
// not the newtype (#580).
func TestFullSliceOfADefinedSliceSlicesItsHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type ints []int

func main() {
	l := ints{1, 2, 3}
	s := l[:1:1]
	_ = s
}
`)
	if !strings.Contains(rust, "ints(Rc::new(RefCell::new(Some({ let __slice_holder = ") {
		t.Fatalf("l[:1:1] should slice the handle inside ints:\n%s", rust)
	}
	if !strings.Contains(rust, "let __max = ") {
		t.Fatalf("l[:1:1] should keep its max:\n%s", rust)
	}
}
