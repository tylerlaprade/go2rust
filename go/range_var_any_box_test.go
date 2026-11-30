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
	if !strings.Contains(rust, "Box::new(i as i64)") {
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
	if strings.Count(rust, "Box::new(r as i32)") < 2 || strings.Contains(rust, "r.borrow()") {
		t.Fatalf("the rune should go into each interface as a rune:\n%s", rust)
	}
}
