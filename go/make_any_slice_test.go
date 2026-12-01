package main

import (
	"strings"
	"testing"
)

// TestMakeAnySliceMakesNilElements checks that make([]any, n) makes each
// element a nil interface value of its own, since a Box<dyn Any> has no
// Clone for vec![x; n] to copy (#422).
func TestMakeAnySliceMakesNilElements(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	a := make([]any, 2)
	b := make([]interface{}, 1, 3)
	fmt.Println(a, b)
}
`)
	if strings.Contains(rust, "vec![Default::default()") {
		t.Fatalf("a []any element should not be cloned from a default:\n%s", rust)
	}
	if strings.Count(rust, "Box::new(GoNilAny) as Box<dyn Any>") < 2 {
		t.Fatalf("each make should fill its slice with nil interface values:\n%s", rust)
	}
}
