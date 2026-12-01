package main

import (
	"strings"
	"testing"
)

// A defined [][]string prints row by row through its Display, from an
// interface and as a struct field (#567).
func TestNamedNestedSliceHasADisplay(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type rows [][]string

type table struct{ Rows rows }

func main() {
	var x any = rows{{"a"}}
	fmt.Println(x, table{})
}
`)
	if !strings.Contains(rust, "format_nested_slice(&self.0)") {
		t.Fatalf("rows should print through format_nested_slice in its Display:\n%s", rust)
	}
}
