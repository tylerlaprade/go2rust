package main

import (
	"strings"
	"testing"
)

// A struct type declared in a function is written as the anonymous struct
// of its fields; when the package compares interface values, a value of it
// can be what they hold, so it gets equality (#521,
// local_struct_values_compare_in_interfaces).
func TestLocalStructsGetEqualityWhenInterfacesAreCompared(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func box() any {
	type pair struct{ A, B int }
	return pair{1, 2}
}

func main() {
	fmt.Println(box() == box())
}
`)
	start := strings.Index(rust, "pub struct AnonymousStruct")
	if start < 0 {
		t.Fatalf("pair is written as an anonymous struct:\n%s", rust)
	}
	derive := rust[strings.LastIndex(rust[:start], "#[derive("):start]
	if !strings.Contains(derive, "PartialEq") && !strings.Contains(rust, "impl PartialEq for AnonymousStruct") {
		t.Fatalf("pair's anonymous struct compares:\n%s", rust)
	}
}
