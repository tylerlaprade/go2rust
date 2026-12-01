package main

import (
	"strings"
	"testing"
)

// A defined []any boxes its literal's and its appends' elements, copies an
// element read with go_any_clone from the slice's handle, and prints
// through format_any_slice (#573).
func TestDefinedAnySliceHoldsBoxedElements(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type list []any

func main() {
	l := list{1, "x"}
	l = append(l, 2.5)
	fmt.Println(l, l[1])
}
`)
	for _, want := range []string{
		"Box::new(\"x\".to_string()) as Box<dyn Any>",
		"__values.push(Box::new(2.5",
		"impl Display for list_ {",
		"format_any_slice(&self.0)",
		"go_any_clone(",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
