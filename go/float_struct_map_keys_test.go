package main

import (
	"strings"
	"testing"
)

// A struct map key with a float field orders its fields by hand: a float
// has no Eq or Ord to derive. -0 and +0 are made one key before total_cmp
// orders the values (#349).
func TestFloatStructMapKeyOrdersItsFieldsByHand(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type F struct{ x float64 }

func main() {
	m := map[F]bool{}
	m[F{1.5}] = true
	_ = m
}
`)
	if strings.Contains(rust, "Eq, PartialOrd, Ord)]\npub struct F") {
		t.Fatalf("F should not derive Eq or Ord over a float:\n%s", rust)
	}
	for _, want := range []string{"impl Eq for F {}", "impl Ord for F {", ".total_cmp(&"} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
