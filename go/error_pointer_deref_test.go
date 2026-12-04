package main

import (
	"strings"
	"testing"
)

// A *error is the error variable's handle, as &err is: *err reads the
// error it holds, and *err != nil asks whether that error is nil.
func TestErrorPointerDereferenceReadsTheVariable(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func wrap(err *error) {
	if *err != nil {
		*err = fmt.Errorf("wrapped: %w", *err)
	}
}

func main() {
	err := fmt.Errorf("x")
	wrap(&err)
	fmt.Println(err)
}
`)
	for _, want := range []string{
		"(*err.borrow()).is_some()",
		"let __err_handle = Rc::new(RefCell::new((*err.borrow()).clone()));",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "(*err.borrow_mut().as_mut().unwrap()).borrow()") {
		t.Fatalf("*err read through the error it holds:\n%s", rust)
	}
}
