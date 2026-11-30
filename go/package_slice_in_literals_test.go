package main

import (
	"strings"
	"testing"
)

// TestPackageSliceInMapLiteralCopiesItsHeader checks that a package-level
// slice stored in a map literal is a copy of its header in a cell of its
// own, which a nil slice holds as None, instead of a move out of the
// global's borrow (#438).
func TestPackageSliceInMapLiteralCopiesItsHeader(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var sliced = []int{1}

func main() {
	m := map[int][]int{0: sliced}
	fmt.Println(m)
}
`)
	if !strings.Contains(rust, ".borrow())).filter(|__header| !__header.is_nil());") {
		t.Fatalf("the map literal should hold a copy of the global's header:\n%s", rust)
	}
}
