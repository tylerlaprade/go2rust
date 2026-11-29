package main

import (
	"strings"
	"testing"
)

// TestAnyMapKeysByValue checks that a map keyed by any is a map of GoAnyKey,
// whose keys are the values the interfaces hold: a plain operand is boxed
// into the key, an interface variable's value is copied into it, nil is the
// key that holds nothing, and a struct the package boxes gets the order a
// key needs (#440).
func TestAnyMapKeysByValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type P struct{ X int }

func main() {
	m := map[any]int{"a": 1}
	m[1] = 2
	var k any = P{1}
	m[k]++
	m[nil] = 3
	x := 4
	m[&x] = 5
	delete(m, "a")
	for key := range m {
		fmt.Println(key)
	}
}
`)
	for _, want := range []string{
		"BTreeMap::<GoAnyKey, ",
		"struct GoAnyKey(",
		"fn go_any_key_cmp(",
		"GoAnyKey(None, 0)",
		"Ord)]\npub struct P {",
		".value();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "GoLocalPtrKey<Box<dyn Any") || strings.Contains(rust, "GoLocalPtrKey<i64>") {
		t.Fatalf("an any key is not keyed by a cell's address:\n%s", rust)
	}
}
