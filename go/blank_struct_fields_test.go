package main

import (
	"strings"
	"testing"
)

func TestStructWithBlankFieldComparesByHand(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type K struct {
	_  int
	ID int
}

func main() {
	a, b := K{1, 2}, K{3, 2}
	m := map[K]int{a: 1}
	fmt.Println(a == b, m[b])
}
`)
	if strings.Contains(rust, "PartialEq, Eq, PartialOrd, Ord)]\npub struct K") {
		t.Fatalf("a struct with a blank field must not derive its comparisons:\n%s", rust)
	}
	if !strings.Contains(rust, "impl PartialEq for K") || !strings.Contains(rust, "impl Ord for K") {
		t.Fatalf("a struct with a blank field should compare by hand:\n%s", rust)
	}
}
