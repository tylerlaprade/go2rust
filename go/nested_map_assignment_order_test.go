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
	key := strings.Index(body, "let __map_outer_key = ")
	call := strings.Index(body, "index()")
	outer := strings.Index(body, "let __map_outer = ")
	value := strings.Index(body, "let __map_value = ")
	if key < 0 || call < key || outer < call || value < outer {
		t.Fatalf("index() should run, and then the inner map be taken, before value() runs:\n%s", body)
	}
}
