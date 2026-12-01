package main

import (
	"strings"
	"testing"
)

// i as i64 < 2 doesn't parse: Rust reads < after a cast's type as its
// generic arguments. The range index's cast is grouped.
func TestRangeIndexCastBeforeLessThanIsGrouped(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	xs := []int{5, 6, 7}
	for i, x := range xs {
		if i < 2 {
			_ = x
		}
	}
}
`)
	if strings.Contains(rust, "as i64 < 2") || !strings.Contains(rust, "(i as i64) < 2") {
		t.Fatalf("the cast should be grouped before <:\n%s", rust)
	}
}
