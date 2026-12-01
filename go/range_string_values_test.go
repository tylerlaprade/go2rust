package main

import (
	"strings"
	"testing"
)

// TestRangeOverStringValueReadsTheString checks that a range over a string
// the translation reads as a bare String, a struct field, a slice element,
// a map entry or a concatenation, ranges over that String instead of
// unwrapping it again as a cell, while a call's cell is still read through.
func TestRangeOverStringValueReadsTheString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type Job struct{ Data string }

func name() string { return "n" }

func main() {
	j := Job{"abc"}
	words := []string{"hi"}
	m := map[string]string{"k": "v"}
	n := 0
	for _, r := range j.Data {
		n += int(r)
	}
	for _, r := range words[0] {
		n += int(r)
	}
	for _, r := range m["k"] {
		n += int(r)
	}
	for _, r := range "a" + j.Data {
		n += int(r)
	}
	for _, r := range name() {
		n += int(r)
	}
	_ = n
}
`)
	if got := strings.Count(rust, "let __range_string: String = "); got != 4 {
		t.Fatalf("want the field, element, entry and concatenation read as a String, got %d:\n%s", got, rust)
	}
	if !strings.Contains(rust, "let __range_string = (*name().borrow().as_ref().unwrap()).clone();") {
		t.Fatalf("a call's string is read out of its cell:\n%s", rust)
	}
}
