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
