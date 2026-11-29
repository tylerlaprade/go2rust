package main

import (
	"regexp"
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
	// In each statement the operand's call runs first, then replace(s),
	// and the slice element or the field's map is read after it.
	for _, want := range []struct{ call, read string }{
		{"let __map_operand = index()", "(*s.borrow()"},
		{"let __map_operand = pick()", "__map_operand.borrow()"},
	} {
		at := strings.Index(rust, want.call)
		if at < 0 {
			t.Fatalf("missing %q:\n%s", want.call, rust)
		}
		line := rust[at:]
		line = line[:strings.Index(line, "\n")]
		value := strings.Index(line, "replace(")
		read := strings.Index(line, want.read)
		if value < 0 || read < value {
			t.Fatalf("%s should be followed by replace(s), and then %s:\n%s", want.call, want.read, line)
		}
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
	// The converted key's statement calls value() and then reads k.
	at := strings.Index(rust, `"v".to_string()`)
	if at < 0 {
		t.Fatalf("missing the converted key's statement:\n%s", rust)
	}
	line := rust[strings.LastIndex(rust[:at], "\n"):]
	line = line[:strings.Index(line[1:], "\n")+1]
	value := strings.Index(line, "value()")
	read := regexp.MustCompile(`\bk(_[0-9]+)?\.borrow\(\)`).FindStringIndex(line)
	if value < 0 || read == nil || read[0] < value {
		t.Fatalf("the converted key should read k after value():\n%s", line)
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

// TestNestedMapStagesShortCircuitKeys checks that flag && on, an outer key
// with no call, is evaluated before flip(), as gc evaluates && where it is.
func TestNestedMapStagesShortCircuitKeys(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var flag = false
var on = true

func flip() string {
	flag = true
	return "k"
}

func main() {
	mm := map[bool]map[string]int{false: {}, true: {}}
	mm[flag && on][flip()] = 7
	fmt.Println(mm)
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	staged := strings.Index(body, "let __map_operand = ")
	call := strings.Index(body, "flip()")
	if staged < 0 || call < staged || !strings.Contains(body[staged:call], "&&") {
		t.Fatalf("flag && on should be staged before flip():\n%s", body)
	}
}

// TestMapReadThroughPointerSlotIsNotStaged checks that (*p)["k"] = v, with
// p a *map the slot rewrite reads as p.get(), reads the map after v, as
// gc reads *p, and that v.(string), an outer key gc copies out where it
// is, is staged before a later call.
func TestMapReadThroughPointerSlotIsNotStaged(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func replace(p *map[string]int) int {
	*p = map[string]int{}
	return 7
}

type box struct{ v any }

var boxed = &box{v: "x"}

func flip() string {
	boxed.v = "y"
	return "k"
}

func main() {
	m := map[string]int{}
	p := &m
	(*p)["k"] = replace(p)
	mm := map[string]map[string]int{"x": {}}
	mm[boxed.v.(string)][flip()] = 1
	fmt.Println(m, mm)
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	if n := strings.Count(body, "let __map_operand = "); n != 1 {
		t.Fatalf("only the asserted key should be staged, found %d:\n%s", n, body)
	}
	staged := strings.Index(body, "let __map_operand = ")
	if call := strings.Index(body[staged:], "flip()"); call < 0 {
		t.Fatalf("the asserted key should be staged before flip():\n%s", body)
	}
}

// TestNestedMapCompoundAssignmentStagesTheOperandCall checks that
// mm[replace(mm)]["r"] += add() and mm[idx()]["r"]++ run the operand's call
// before the map is borrowed for the update (#433).
func TestNestedMapCompoundAssignmentStagesTheOperandCall(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func replace(mm map[string]map[string]int) string {
	mm["x"] = map[string]int{}
	return "x"
}

func idx() string { return "x" }

func add() int { return 5 }

func main() {
	mm := map[string]map[string]int{"x": {}}
	mm[replace(mm)]["r"] += add()
	mm[idx()]["r"]++
	fmt.Println(mm)
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	for _, call := range []string{"let __map_operand = replace(", "let __map_operand = idx()"} {
		at := strings.Index(body, call)
		if at < 0 {
			t.Fatalf("missing %q:\n%s", call, body)
		}
		line := body[at:]
		line = line[:strings.Index(line, "\n")]
		if !strings.Contains(line, "let __map_holder") || strings.Index(line, "let __map_holder") < len(call) {
			t.Fatalf("%s should run before the map is borrowed:\n%s", call, line)
		}
	}
}
