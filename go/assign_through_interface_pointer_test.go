package main

import (
	"strings"
	"testing"
)

// *p = v with p a pointer to an interface variable stores a copy of the
// value v holds, and nil as None (#554, assign_through_interface_pointer).
func TestAssignThroughAPointerToAnInterface(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Shape interface{ Area() int }

type sq struct{ n int }

func (s sq) Area() int { return s.n * s.n }

func main() {
	var a Shape = sq{1}
	b := Shape(sq{2})
	p := &a
	*p = b
	*p = nil
	fmt.Println(a == nil)
}
`)
	for _, want := range []string{
		"{ let new_val = { let __iface_handle = b.clone(); let __iface_value = (*__iface_handle.borrow()).clone(); __iface_value }; *p.borrow_mut() = new_val; }",
		"let __iface_value = (*__iface_handle.borrow()).clone(); __iface_value }; *p.borrow_mut() = new_val; }",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "let new_val = (*b.borrow().as_ref().unwrap());") {
		t.Fatalf("b's box is moved out of its cell:\n%s", rust)
	}
}
