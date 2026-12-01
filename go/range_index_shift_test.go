package main

import (
	"strings"
	"testing"
)

// A range index is a usize in Rust and an int in Go: i << 1, -i and ^i
// cast it first, so they give an int (#578).
func TestShiftedAndNegatedRangeIndexIsAGoInt(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	ns := []int{4, 5}
	for i, n := range ns {
		a := i << 1
		b := -i
		c := ^i
		_, _, _, _ = a, b, c, n
	}
}
`)
	for _, want := range []string{"(i as i64) << 1", "-((i as i64))", "!(i as i64)"} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
