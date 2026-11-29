package main

import (
	"strings"
	"testing"
)

// mm[index()]["k"] = value() calls index() before value(), and reads the
// inner map after both, as gc does (#351).
func TestNestedMapAssignmentTakesTheMapBeforeTheValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func index() string { return "x" }

func value() int { return 5 }

func main() {
	mm := map[string]map[string]int{"x": {}}
	mm[index()]["k"] = value()
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	key := strings.Index(body, "let __map_outer_key = ")
	call := strings.Index(body, "index()")
	value := strings.Index(body, "let __map_value = ")
	lookup := strings.Index(body, "let __map_holder = { let __map_outer_handle = ")
	if key < 0 || call < key || value < call || lookup < value {
		t.Fatalf("index() should run before value(), and the inner map be read after both:\n%s", body)
	}
}
