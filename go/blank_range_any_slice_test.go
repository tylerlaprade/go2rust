package main

import (
	"strings"
	"testing"
)

// for range xs over a []any iterated its index range with .iter(), which a
// Range has not.
func TestBlankRangeOverAnySliceIteratesTheIndexRange(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	items := []any{1, "a", nil}
	n := 0
	for range items {
		n++
	}
	fmt.Println(n)
}
`)
	if !strings.Contains(rust, "let __range_values = 0..__range_len;") {
		t.Fatalf("expected the index range of the []any:\n%s", rust)
	}
	if strings.Contains(rust, "for _ in __range_values.iter()") || !strings.Contains(rust, "for _ in __range_values {") {
		t.Fatalf("the loop should iterate the index range itself:\n%s", rust)
	}
}
