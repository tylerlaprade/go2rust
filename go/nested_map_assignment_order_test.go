package main

import (
	"strings"
	"testing"
)

// mm[index()]["k"] = value() takes the inner map's handle, and so calls
// index(), before it evaluates value(), as Go orders an assignment (#351).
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
	holder := strings.Index(body, "let __map_holder = ")
	call := strings.Index(body, "index()")
	value := strings.Index(body, "let __map_value = ")
	if holder < 0 || call < holder || value < call {
		t.Fatalf("the inner map should be taken, calling index(), before value() runs:\n%s", body)
	}
}
