package main

import (
	"strings"
	"testing"
)

// fmt prints a pointer to an int as its address, and a nil one as <nil>:
// the pointee isn't read, which panicked for nil.
func TestScalarPointerVariablePrintsAddressOrNil(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	var ip *int
	fmt.Println(ip)
}
`)
	want := `{ let __pointer = ip.clone(); let v = &__pointer; if v.try_borrow().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Rc::as_ptr(v)) } }`
	if !strings.Contains(rust, want) {
		t.Fatalf("missing %q:\n%s", want, rust)
	}
}
