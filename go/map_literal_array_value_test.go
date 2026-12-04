package main

import (
	"strings"
	"testing"
)

// A map literal's value written as an explicit array literal goes into the
// entry's cell as the bare array, as an elided one does.
func TestMapLiteralExplicitArrayValueIsBare(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	m := map[int][2]int{0: [2]int{7, 8}, 1: {9, 10}}
	fmt.Println(m)
}
`)
	for _, want := range []string{
		"(0i64, Rc::new(RefCell::new(Some([7i64, 8i64]))))",
		"(1i64, Rc::new(RefCell::new(Some([9i64, 10i64]))))",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
