package main

import (
	"strings"
	"testing"
)

// TestErrorsIsComparesValueErrorsByValue checks that errors.Is and == on
// errors compare two errors of a comparable error type whose value is the
// error by value, as Go does (#510).
func TestErrorsIsComparesValueErrorsByValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type Code int

func (c Code) Error() string { return "code" }

type Detail struct{ N int }

type Pair struct{ D Detail }

func (p Pair) Error() string { return "pair" }

func main() {
	var a error = Code(1)
	var b error = Pair{Detail{1}}
	fmt.Println(errors.Is(a, Code(1)), a == b, b == Pair{Detail{1}})
}
`)
	for _, want := range []string{
		"fn go_error_value_eq(",
		"if let (Some(__a), Some(__b)) = (e.downcast_ref::<Code>(), target.downcast_ref::<Code>()) { return __a == __b; }",
		"if let (Some(__a), Some(__b)) = (e.downcast_ref::<Pair>(), target.downcast_ref::<Pair>()) { return __a == __b; }",
		"std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target)",
		"std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r)",
		"#[derive(Debug, Clone, PartialEq)]\npub struct Pair {",
		"#[derive(Debug, Clone, PartialEq)]\npub struct Detail {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// TestPointerErrorsAreComparedByIdentity checks that an error type the
// program boxes through a pointer, and a pointer-receiver error type, get no
// value comparison: two pointers to equal values are two errors (#510).
func TestPointerErrorsAreComparedByIdentity(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type Pair struct{ A int }

func (p Pair) Error() string { return "pair" }

type PtrErr struct{ msg string }

func (p *PtrErr) Error() string { return p.msg }

func main() {
	var a, b error = &Pair{1}, &Pair{1}
	p := &PtrErr{"x"}
	var c, d error = p, &PtrErr{"x"}
	fmt.Println(a == b, errors.Is(a, b), c == d, errors.Is(c, d))
}
`)
	for _, unwanted := range []string{"downcast_ref::<Pair>(), target", "downcast_ref::<PtrErr>(), target"} {
		if strings.Contains(rust, unwanted) {
			t.Fatalf("a pointer error is compared by identity only, found %q:\n%s", unwanted, rust)
		}
	}
}
