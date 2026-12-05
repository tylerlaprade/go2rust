package main

import (
	"strings"
	"testing"
)

// The value of a range over a map[K]any is the interface's cell, bound
// bare. %v read it through the cell, but %T passed the cell to
// __go_type_name, which didn't build.
func TestMapRangeAnyValueTypeNameReadsTheCell(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	m := map[string]any{"a": 1}
	for k, v := range m {
		fmt.Printf("%s %v %T\n", k, v, v)
	}
}
`)
	if strings.Contains(rust, "__go_type_name(v)") {
		t.Fatalf("%%T should read the value out of its cell:\n%s", rust)
	}
	if !strings.Contains(rust, "__go_type_name(&**__any_value)") {
		t.Fatalf("expected %%T of the boxed value:\n%s", rust)
	}
}
