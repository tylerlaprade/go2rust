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

// A struct declared in a function and used as a key does not mark a
// package-level defined array of the same name, which no key holds: that
// array, of floats, has no Ord to write.
func TestLocalKeyStructDoesNotMarkSameNamedArray(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type A [1]float64

type Point struct{ X, Y int }

type Pair [2]Point

type K struct{ R Pair }

func main() {
	var a A
	fmt.Println(a)
	{
		type A struct{ X int }
		m := map[A]int{{1}: 2}
		fmt.Println(m[A{1}])
	}
	keys := map[K]string{}
	fmt.Println(len(keys))
}
`)
	if strings.Contains(rust, "impl Ord for A ") {
		t.Fatalf("the package-level array A is no key's field:\n%s", rust)
	}
	if !strings.Contains(rust, "impl Ord for Pair ") {
		t.Fatalf("Pair, a key's field, should be ordered:\n%s", rust)
	}
}
