package main

import (
	"strings"
	"testing"
)

// for k, v = range m gives the existing v Go's copy of the value in the
// entry's cell, and a map value held as a handle rebinds the variable to
// that handle (#367).
func TestMapRangeAssignsExistingValueVariables(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	m := map[string]int{"a": 7}
	var k string
	var v int
	for k, v = range m {
	}
	inner := map[string]map[string]int{"m": {}}
	var im map[string]int
	for k, im = range inner {
	}
	_, _, _ = k, v, im
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	for _, want := range []string{
		"let __range_v = { let __range_value_guard = __range_v.borrow(); (*__range_value_guard.as_ref().unwrap()).clone() };",
		"*v.borrow_mut() = Some(new_val);",
		"im = new_val;",
	} {
		if !strings.Contains(body, want) {
			t.Fatalf("missing %q:\n%s", want, body)
		}
	}
}
