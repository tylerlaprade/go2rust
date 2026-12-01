package main

import (
	"strings"
	"testing"
)

// *s.f++ and *ps[0] += 2 bind the pointer's handle before taking a guard
// on it: read in place, the handle borrows the guard on s or ps, which the
// guard on the handle would outlive (#591).
func TestIncrementThroughAFieldOrElementPointerBindsItsHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type S struct{ f *int }

func main() {
	x := 1
	s := S{&x}
	*s.f++
	ps := []*int{&x}
	*ps[0] += 2
}
`)
	if strings.Contains(rust, ".f.borrow_mut()") || strings.Contains(rust, ".clone().borrow_mut()") {
		t.Fatalf("the guard should be taken on a bound handle, not one read through another guard:\n%s", rust)
	}
	if strings.Count(rust, "let mut guard = __target.borrow_mut()") != 2 {
		t.Fatalf("both mutations should take their guard on __target:\n%s", rust)
	}
}
