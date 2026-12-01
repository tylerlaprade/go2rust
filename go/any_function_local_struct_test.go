package main

import (
	"strings"
	"testing"
)

// TestAnyHelpersNameAFunctionLocalStruct checks that go_any_try_clone and
// format_any, which are top-level helpers, name a struct type declared in
// a function by the anonymous struct it is written as (#413), and leave
// out a function-local type of another kind, which they cannot name.
func TestAnyHelpersNameAFunctionLocalStruct(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type T struct{ n int }
	type L int
	var v any = T{1}
	w := v
	w = 2
	var l any = L(3)
	fmt.Println(v, w, l)
}
`)
	clone := rust[strings.Index(rust, "fn go_any_try_clone"):]
	clone = clone[:strings.Index(clone, "\n}\n")]
	if !strings.Contains(clone, "downcast_ref::<AnonymousStruct") {
		t.Fatalf("go_any_try_clone should copy T as its anonymous struct:\n%s", clone)
	}
	if strings.Contains(clone, "downcast_ref::<T>") {
		t.Fatalf("go_any_try_clone names a function-local struct:\n%s", clone)
	}
	// A function-local scalar type is hoisted to the top level as the
	// newtype a package-level one is, so the helper names it.
	if !strings.Contains(clone, "downcast_ref::<L>") || !strings.Contains(rust, "\npub struct L(") {
		t.Fatalf("go_any_try_clone should copy L as its hoisted newtype:\n%s", clone)
	}
}
