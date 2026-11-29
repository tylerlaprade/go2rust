package main

import (
	"strings"
	"testing"
)

// An interface{} value read out of a map by w := m[k] or w, ok := m[k] is
// copied into the variable's own cell, not the entry's (#412).
func TestAnyMapReadIsCopied(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	vals := map[string]any{"a": 1}
	w := vals["a"]
	z, ok := vals["a"]
	w, z = 2, 3
	fmt.Println(w, z, ok, vals["a"])
}
`)
	if n := strings.Count(rust, "go_any_handle_copy(&"); n < 2 {
		t.Fatalf("both reads should copy the value, got %d:\n%s", n, rust)
	}
	if !strings.Contains(rust, "Some(v) => (go_any_handle_copy(&v), true)") {
		t.Fatalf("the comma-ok read should copy the value:\n%s", rust)
	}
}
