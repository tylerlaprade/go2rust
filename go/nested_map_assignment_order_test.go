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
	key := strings.Index(body, "let __map_operand = ")
	call := strings.Index(body, "index()")
	value := strings.Index(body, "let __map_value = ")
	lookup := strings.LastIndex(body, "__map_operand")
	if key < 0 || call < key || value < call || lookup < value {
		t.Fatalf("index() should run before value(), and the inner map be read after both:\n%s", body)
	}
}

// A map operand that makes a call and is not a chain of maps, a slice
// element or a field of a call's result, has its call staged first and
// its map read after the value, as gc reads it (#351).
func TestMapOperandCallsAreStagedBeforeTheValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type store struct{ m map[string]int }

var stores = []*store{{m: map[string]int{}}}

func index() int { return 0 }

func pick() *store { return stores[0] }

func replace(s []map[string]int) int {
	s[0] = map[string]int{}
	return 7
}

func main() {
	s := []map[string]int{{}}
	s[index()]["k"] = replace(s)
	pick().m["k"] = replace(s)
	fmt.Println(s, stores[0].m)
}
`)
	if n := strings.Count(rust, "let __map_operand = "); n != 2 {
		t.Fatalf("each operand's call should be staged, got %d:\n%s", n, rust)
	}
	if strings.Contains(rust, "let __map_holder = { let __seq_holder") {
		t.Fatalf("the slice's map should be read after the value:\n%s", rust)
	}
}

// A conversion in an outer key calls nothing, so the key is read after the
// value, and a chain's slice base has its call staged and its maps read
// after the value (#351).
func TestNestedMapConversionKeyAndSliceBase(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Key string

var k Key = "x"

func index() int { return 0 }

func value() int {
	k = "y"
	return 4
}

func main() {
	mm := map[string]map[string]int{"x": {}, "y": {}}
	mm[string(k)]["v"] = value()
	chain := []map[string]map[string]int{{"x": {}}}
	chain[index()]["x"]["k"] = value()
	fmt.Println(mm, chain)
}
`)
	if strings.Contains(rust, "let __map_outer_key_0 = ") && strings.Index(rust, "let __map_outer_key_0 = ") < strings.Index(rust, "let __map_value = ") {
		t.Fatalf("the converted key should be read after the value:\n%s", rust)
	}
	if !strings.Contains(rust, "let __map_operand = ") {
		t.Fatalf("the chain's base should have its call staged:\n%s", rust)
	}
}

// TestNestedMapBinaryKeyStagesOnlyItsCall checks that prefix + blank(), an
// outer key, has only blank() staged before the value: prefix is read
// after value() changes it, as gc reads it.
func TestNestedMapBinaryKeyStagesOnlyItsCall(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var prefix = "x"

func blank() string { return "" }

func value() int {
	prefix = "y"
	return 8
}

func main() {
	mm := map[string]map[string]int{"x": {}, "y": {}}
	mm[prefix+blank()]["k"] = value()
	fmt.Println(mm)
}
`)
	staged := strings.Index(rust, "let __map_operand = ")
	if staged < 0 {
		t.Fatalf("blank() should be staged:\n%s", rust)
	}
	line := rust[staged:]
	if end := strings.Index(line, ";"); end >= 0 {
		line = line[:end]
	}
	if !strings.Contains(line, "blank()") || strings.Contains(line, "prefix") {
		t.Fatalf("only blank() should be staged, not prefix: %s\n%s", line, rust)
	}
}

// TestNestedMapStagesCallsInsideAddressAndAssertion checks that an outer
// key &elems[index()] and an operand s[index()].(map[string]int) have only
// index() staged: the element's address and the assertion come after the
// value, which may replace elems or s[0], as gc orders them.
func TestNestedMapStagesCallsInsideAddressAndAssertion(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var elems = []int{0}
var s = []any{map[string]int{}}

func index() int { return 0 }

func value() int {
	elems = []int{0}
	s[0] = map[string]int{}
	return 4
}

func main() {
	mm := map[*int]map[string]int{}
	mm[&elems[index()]]["k"] = value()
	s[index()].(map[string]int)["k"] = value()
	fmt.Println(len(mm))
}
`)
	staged := 0
	for rest := rust; ; {
		at := strings.Index(rest, "let __map_operand")
		if at < 0 {
			break
		}
		line := rest[at:]
		if end := strings.Index(line, ";"); end >= 0 {
			line = line[:end]
		}
		if !strings.Contains(line, "index()") || strings.Contains(line, "elems") || strings.Contains(line, "s_1") {
			t.Fatalf("only index() should be staged: %s\n%s", line, rust)
		}
		staged++
		rest = rest[at+1:]
	}
	if staged != 2 {
		t.Fatalf("index() should be staged once in each assignment, found %d:\n%s", staged, rust)
	}
}
