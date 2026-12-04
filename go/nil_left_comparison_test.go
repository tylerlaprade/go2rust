package main

import (
	"strings"
	"testing"
)

// nil == x is written as x == nil is.
func TestNilOnTheLeftOfAComparison(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var cache []string

func main() {
	fmt.Println(nil == cache, cache == nil)
}
`)
	if strings.Contains(rust, "let __tmp_x = None;") {
		t.Fatalf("nil == cache compared None with the slice:\n%s", rust)
	}
	check := "{ let __nil_result = (*cache.borrow()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }"
	if strings.Count(rust, check) != 2 {
		t.Fatalf("nil == cache and cache == nil should both be %q:\n%s", check, rust)
	}
}
