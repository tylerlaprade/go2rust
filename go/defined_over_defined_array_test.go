package main

import (
	"strings"
	"testing"
)

func TestDefinedTypeOverDefinedArrayHoldsTheArray(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type row [2]int

type copied row

func main() {
	c := copied{1, 2}
	c[1] = 5
	r := row(c)
	fmt.Println(c, r, len(c))
}
`)
	if !strings.Contains(rust, "(pub Rc<RefCell<Option<[i64; 2]>>>);") || strings.Contains(rust, "Option<row>") {
		t.Fatalf("copied should hold the array's cell, as row does:\n%s", rust)
	}
}
