package main

import (
	"strings"
	"testing"
)

// TestAnySliceElementCopiesBoxTheirValue checks that e[i] = v, e[i] = d[i]
// and copy(e, d) between []any put a box of its own in each element, since
// a Box<dyn Any> has no Clone and an interface variable is a cell (#426).
func TestAnySliceElementCopiesBoxTheirValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	d := []any{1, "two"}
	e := []any{nil, nil}
	var v any = 2.5
	e[0] = v
	e[1] = d[0]
	copy(e, d)
	fmt.Println(e)
}
`)
	if strings.Contains(rust, "to_vec()") || strings.Contains(rust, "_src[_i].clone()") {
		t.Fatalf("copy should not clone a Box<dyn Any>:\n%s", rust)
	}
	if !strings.Contains(rust, "go_any_clone(_src[_i].as_ref())") {
		t.Fatalf("copy should box each element's value:\n%s", rust)
	}
	if strings.Count(rust, "let __rhs = {") < 2 {
		t.Fatalf("e[0] = v and e[1] = d[0] should box their values:\n%s", rust)
	}
}
