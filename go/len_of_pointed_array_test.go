package main

import (
	"strings"
	"testing"
)

// len and cap of the array a pointer points to are the array's length,
// named or not, and the pointer is not read (#546, len_of_pointed_arrays).
func TestLenOfAPointedArrayIsItsLength(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type grid [2]int

func main() {
	gr := grid{7, 8}
	pg := &gr
	pa := &[4]int{1, 2, 3, 4}
	fmt.Println(len(*pg), cap(*pg), len(*pa))
}
`)
	if !strings.Contains(rust, `format!("{}", 2usize), format!("{}", 2usize), format!("{}", 4usize)`) {
		t.Fatalf("len(*pg), cap(*pg) and len(*pa) are the arrays' lengths:\n%s", rust)
	}
}

// len(*ps[len(s)]) is not a constant, as go/types says and Go 1.25 runs it:
// the index is evaluated and may panic, so it is not written as 3usize.
func TestLenOfAPointedArrayThroughANonConstantIndexIsEvaluated(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func through(ps [1]*[3]int, s []int) int {
	return len(*ps[len(s)])
}

func main() {
	var ps [1]*[3]int
	fmt.Println(len(*ps[0]), through(ps, nil))
}
`)
	fn := rust[strings.Index(rust, "pub fn through"):]
	fn = fn[:strings.Index(fn, "\n}\n")]
	if !strings.Contains(fn, "{ let __array_ptr = ") || !strings.Contains(fn, "let __len = (*__array_ptr.borrow()).as_ref().map(|_| 3usize).unwrap(); __len }") {
		t.Fatalf("len(*ps[len(s)]) reads the element at len(s) and its cell:\n%s", fn)
	}
	if !strings.Contains(rust, `format!("{}", 3usize)`) {
		t.Fatalf("len(*ps[0]) is a constant:\n%s", rust)
	}
}
