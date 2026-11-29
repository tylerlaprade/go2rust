package main

import (
	"strings"
	"testing"
)

// A map keyed by an array of structs gives the struct the Ord a key needs,
// names an unnamed struct element, and prints each key's elements (#363).
func TestMapArrayOfStructKeysOrderAndPrint(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type K struct{ x int }

func main() {
	arr := map[[2]K]string{{{1}, {2}}: "a"}
	anon := map[[1]struct{ a int }]bool{{{1}}: true}
	fmt.Println(arr, len(anon))
}
`)
	if !strings.Contains(rust, "PartialOrd, Ord)]\npub struct K") && !strings.Contains(rust, "impl Ord for K") {
		t.Fatalf("K should be ordered as part of a map key:\n%s", rust)
	}
	for _, want := range []string{"format_slice_values(&__key[..])", "BTreeMap::<[AnonymousStruct"} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "unknown struct") {
		t.Fatalf("the unnamed struct element should be named:\n%s", rust)
	}
}
