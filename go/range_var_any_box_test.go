package main

import (
	"strings"
	"testing"
)

func TestRangeIndexBoxesAsGoInt(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	var x any
	for i := range []int{5} {
		x = i
	}
	fmt.Println(x == any(0))
}
`)
	// The index is bound as the Go int it is and boxed as one.
	if !strings.Contains(rust, "let i = __range_index as i64;") || !strings.Contains(rust, "Box::new(i) as Box<dyn Any>") {
		t.Fatalf("the range index should go into the interface as an int:\n%s", rust)
	}
}

func TestStringRangeRuneBoxesAsGoRune(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	vals := []any{}
	for _, r := range "a" {
		vals = append(vals, r)
		fmt.Println(any(r) == any('a'))
	}
	fmt.Println(vals)
}
`)
	if !strings.Contains(rust, "let r = __range_r as i32;") || strings.Count(rust, "Box::new(r)") < 2 || strings.Contains(rust, "r.borrow()") {
		t.Fatalf("the rune should go into each interface as a rune:\n%s", rust)
	}
}
