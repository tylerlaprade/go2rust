package main

import (
	"strings"
	"testing"
)

// for i := 0; ... and switch v := ...; declare a variable of the
// statement's own. When the enclosing function already has one of that
// name, the statement goes in a Rust block, so the outer variable is the
// one read after it; regexp's extract read the loop's index and returned
// the template unconsumed.
func TestForAndSwitchInitsThatShadowLocalsGetABlock(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func last(m map[string]int) (int, int) {
	i := 10
	for i := 0; i < 5; i++ {
	}
	v := -1
	switch v := len(m); {
	case v > 0:
	}
	for j := 0; j < 2; j++ {
	}
	return i, v
}

func main() { last(nil) }
`)
	if !strings.Contains(rust, "{\n    let mut i = ") {
		t.Fatalf("the loop that redeclares i should be in a block:\n%s", rust)
	}
	if !strings.Contains(rust, "{\n    let mut v = ") {
		t.Fatalf("the switch that redeclares v should be in a block:\n%s", rust)
	}
	if strings.Contains(rust, "{\n    let mut j = ") {
		t.Fatalf("a loop variable that shadows nothing needs no block:\n%s", rust)
	}
}
