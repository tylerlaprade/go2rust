package main

import (
	"strings"
	"testing"
)

// A defined array type a map key's struct holds gets the equality and
// order the key needs, comparing its cell's arrays, and a cell compared
// with itself is equal without a second lock (#344).
func TestDefinedArrayKeyFieldIsOrdered(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type Point struct{ X int }

type Pair [2]Point

type K struct{ R Pair }

func main() {
	p := map[K]string{}
	p[K{Pair{{1}, {2}}}] = "pair"
	_ = K{} == K{}
}
`)
	for _, want := range []string{
		"impl PartialEq for Pair {",
		"impl Eq for Pair {}",
		"impl Ord for Pair {",
		"::ptr_eq(&self.0, &other.0) { return std::cmp::Ordering::Equal; }",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
