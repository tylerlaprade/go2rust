package main

import (
	"strings"
	"testing"
)

// TestLocalDefinedScalarTypeIsHoistedNewtype checks that a defined type over
// a basic type declared in a function becomes the newtype a package-level
// one is, written once at the top level, and that a variable of it is copied
// into a map literal instead of moved out of its cell.
func TestLocalDefinedScalarTypeIsHoistedNewtype(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type Count int
	type Flag bool
	var total Count = 12
	var on Flag = total > 10
	counts := map[string]Count{"a": total}
	fmt.Println(counts["a"], on, !on)
}
`)
	for _, want := range []string{
		"pub struct Count(",
		"pub struct Flag(",
		`("a".to_string(), Rc::new(RefCell::new(Some((*total.borrow().as_ref().unwrap()).clone()))))`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Count(rust, "pub struct Count(") != 1 {
		t.Fatalf("the local type is written once:\n%s", rust)
	}
	if !strings.Contains(rust, "\npub struct Count(") {
		t.Fatalf("the local type is hoisted out of main to the top level:\n%s", rust)
	}
}
