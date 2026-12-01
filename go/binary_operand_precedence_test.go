package main

import (
	"go/token"
	"strings"
	"testing"
)

// A binary operand written beside its operator is grouped in parentheses
// where Rust would read the text otherwise than Go: &, |, ^ and shifts
// against + and -, chained comparisons, and a cast before < (#541,
// operator_precedence_mixed_levels).
func TestBinaryOperandsAreGroupedAsGoGroupsThem(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	a, b, c := 6, 3, 1
	var m, u uint8 = 3, 9
	fmt.Println(a&b+c, c+a<<1, a < b == (c < a), m+1 < u, a*b+c)
}
`)
	for _, want := range []string{
		"((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())",
		"(*c.borrow().as_ref().unwrap()) + ((*a.borrow().as_ref().unwrap()) << ",
		"((*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap())) == ",
		"((*m.borrow().as_ref().unwrap()) + 1 as u8) < (*u.borrow().as_ref().unwrap())",
		// * binds tighter than + in both languages.
		"(*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

func TestBinaryOperandNeedsParens(t *testing.T) {
	for _, tc := range []struct {
		parent, child token.Token
		left, want    bool
	}{
		{token.ADD, token.AND, true, true},
		{token.ADD, token.MUL, true, false},
		{token.ADD, token.ADD, true, false},
		{token.SUB, token.SUB, false, true},
		{token.ADD, token.SHL, false, true},
		{token.OR, token.ADD, true, false},
		{token.EQL, token.LSS, true, true},
		{token.LAND, token.EQL, true, false},
		{token.LOR, token.LAND, false, false},
	} {
		if got := binaryOperandNeedsParens(tc.parent, tc.child, tc.left); got != tc.want {
			t.Errorf("%s under %s (left %v): %v, want %v", tc.child, tc.parent, tc.left, got, tc.want)
		}
	}
}
