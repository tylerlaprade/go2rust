package main

import (
	"strings"
	"testing"
)

// A goto inside a range loop's body to a label in that body is lowered as
// one in a for loop's body is: the label's block, which the goto breaks.
func TestGotoInsideARangeBodyIsLowered(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func find(xs []int, target int) int {
	for i := range xs {
		if xs[i] == target {
			goto found
		}
		continue
	found:
		return i
	}
	return -1
}
`)
	for _, want := range []string{
		"'__go_loop_1: for __range_index in",
		"let i = __range_index as i64;",
		"'found: {",
		"break 'found;",
		"continue '__go_loop_1;",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A goto the lowering doesn't plan, to a label in a block it doesn't lower,
// fails loudly instead of falling through.
func TestUnplannedGotoFailsLoudly(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func f(x int) int {
	if x > 0 {
		if x > 1 {
			goto big
		}
		return 1
	big:
		return 2
	}
	return 0
}
`)
	if !strings.Contains(rust, `unimplemented!("goto big out of a block the translation doesn't lower")`) {
		t.Fatalf("the goto should fail loudly:\n%s", rust)
	}
}
