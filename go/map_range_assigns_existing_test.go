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

// A nil slice entry, and a nil slice field, assign a nil slice: the header
// is read out of the cell, which holds None, not unwrapped (#367).
func TestMapRangeAssignsNilSliceEntry(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	m := map[string][]int{"n": nil}
	var k string
	var sl []int
	for k, sl = range m {
	}
	var field struct{ xs []int }
	sl = field.xs
	fmt.Println(k, sl == nil)
}
`)
	for _, want := range []string{
		"GoSliceHeader::go_slice_header(&__range_sl)",
		"GoSliceHeader::go_slice_header(&((*field.borrow().as_ref().unwrap()).xs))",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q:\n%s", want, rust)
		}
	}
}

// A defined slice type's map values range into a []int through the
// newtype's cell, and into a variable of the type by value (#367).
func TestMapRangeAssignsDefinedSliceValues(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Items []int

func main() {
	m := map[string]Items{"i": {4, 5}}
	var k string
	var sl []int
	for k, sl = range m {
	}
	var it Items
	for k, it = range m {
	}
	fmt.Println(k, sl, it)
}
`)
	for _, want := range []string{
		"GoSliceHeader::go_slice_header(&(__range_sl).0)",
		"__range_value_guard.as_ref().cloned().unwrap_or_default()",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q:\n%s", want, rust)
		}
	}
}
