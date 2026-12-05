package main

import (
	"strings"
	"testing"
)

// A range index is an int in Go: i << 1, -i and ^i give an int (#578).
// The loop counts in a usize and binds the index as the int.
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
	for _, want := range []string{"let i = __range_index as i64;", "Some(i << 1)", "Some(-(i))", "Some(!i)"} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
