package main

import (
	"strings"
	"testing"
)

// TestErrorsIsComparesValueErrorsByValue checks that errors.Is and == on
// errors compare two errors of a comparable error type whose value is the
// error by value, as Go does, and pointer errors by identity (#510).
func TestErrorsIsComparesValueErrorsByValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type Code int

func (c Code) Error() string { return "code" }

type Pair struct{ A, B int }

func (p Pair) Error() string { return "pair" }

type PtrErr struct{}

func (p *PtrErr) Error() string { return "ptr" }

func main() {
	var a error = Code(1)
	var b error = Pair{1, 2}
	fmt.Println(errors.Is(a, Code(1)), a == b, b == Pair{1, 2})
}
`)
	for _, want := range []string{
		"fn go_error_value_eq(",
		"if let (Some(__a), Some(__b)) = (e.downcast_ref::<Code>(), target.downcast_ref::<Code>()) { return __a == __b; }",
		"if let (Some(__a), Some(__b)) = (e.downcast_ref::<Pair>(), target.downcast_ref::<Pair>()) { return __a == __b; }",
		"std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target)",
		"std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r)",
		"#[derive(Debug, Clone, PartialEq)]\npub struct Pair {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "downcast_ref::<PtrErr>(), target") {
		t.Fatalf("a pointer error is compared by identity only:\n%s", rust)
	}
}
