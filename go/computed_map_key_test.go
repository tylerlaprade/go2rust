package main

import (
	"strings"
	"testing"
)

// A map key computed with a binary operator is borrowed whole: &k + f()
// would borrow k alone and hand the map an owned key.
func TestComputedMapKeysAreBorrowedWhole(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func next() int { return 1 }

func main() {
	m := map[int]string{1: "one", 2: "two"}
	k := 1
	delete(m, k+next())
	fmt.Println(m[k*0+next()])
}
`)
	for _, want := range []string{
		"let __delete_key = &((*k.borrow().as_ref().unwrap()) + next());",
		"__map.get(&((*k.borrow().as_ref().unwrap()) * 0 + next()))",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}

func TestRustExprHasTopLevelOperator(t *testing.T) {
	cases := map[string]bool{
		"len(w) as i64":         true,
		"a + b":                 true,
		"1 << i":                true,
		"x":                     false,
		"f(a + b)":              false,
		"{ let x = a + b; x }":  false,
		`format!("{} + {}", a)`: false,
		"-x":                    false,
	}
	for expr, want := range cases {
		if got := rustExprHasTopLevelOperator(expr); got != want {
			t.Errorf("rustExprHasTopLevelOperator(%q) = %v, want %v", expr, got, want)
		}
	}
}
