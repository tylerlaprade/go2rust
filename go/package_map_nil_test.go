package main

import (
	"strings"
	"testing"
)

// A package-level map without an initializer is a nil map.
func TestPackageMapStartsNil(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var counts map[string]int
var seeded = map[string]int{"a": 1}

func main() {
	fmt.Println(counts == nil, seeded == nil)
}
`)
	for _, want := range []string{
		"*counts.borrow_mut() = None;",
		"*seeded.borrow_mut() = None;",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
