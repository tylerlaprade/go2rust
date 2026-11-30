package main

import (
	"strings"
	"testing"
)

// TestSliceElementPointerKeyIsTheElementAddress checks that a map key made
// from &s[i] is ordered by the element's address, as == compares it, and
// not by the header copy each pointer holds (#430).
func TestSliceElementPointerKeyIsTheElementAddress(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	s := []int{1, 2}
	m := map[*int]string{&s[0]: "first"}
	fmt.Println(m[&s[0]], len(m))
}
`)
	if !strings.Contains(rust, "Repr::SliceElem(_, _, __id) => (2, __id.0, __id.1)") {
		t.Fatalf("a slice element key should be ordered by the element's address:\n%s", rust)
	}
	if !strings.Contains(rust, "let __id = ptr.identity();") {
		t.Fatalf("the key should take the address from the pointer:\n%s", rust)
	}
}
