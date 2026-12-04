package main

import (
	"strings"
	"testing"
)

// A package-level variable passed to a deferred call is read at the defer
// statement, as Go evaluates every argument there; the deferred closure
// read the variable when it ran.
func TestDeferEvaluatesPackageVariableArgumentAtTheStatement(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var total int

func main() {
	defer fmt.Println("deferred:", total)
	total = 100
}
`)
	for _, want := range []string{
		"let mut __go_call_arg_1 = { let __owned = total.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) };",
		"(*__go_call_arg_1_defer_captured.borrow().as_ref().unwrap())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
