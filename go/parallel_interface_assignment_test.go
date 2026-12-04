package main

import (
	"strings"
	"testing"
)

// A parallel assignment boxes a concrete value into an interface{} target,
// copies an interface{} value into one, and writes *h of a defined slice
// receiver from the newtype its temporary is.
func TestParallelAssignmentIntoInterfacesAndReceiver(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type IntHeap []int

func (h *IntHeap) Pop() (v any) {
	*h, v = (*h)[:len(*h)-1], (*h)[len(*h)-1]
	return
}

func main() {
	var a, b any = 1, "x"
	a, b = b, a
	h := &IntHeap{1, 2}
	fmt.Println(a, b, h.Pop())
}
`)
	for _, want := range []string{
		"*self.0.borrow_mut() = __tmp_0.0.borrow_mut().take();",
		"as Box<dyn Any>;",
		"let __tmp_0 = go_any_handle_copy(&b);",
		"*a.borrow_mut() = __tmp_0.borrow_mut().take();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
