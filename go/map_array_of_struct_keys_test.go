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

// A nested array key prints each array level in brackets, and an assigned
// key that the value reads is stored as Go's copy of the array (#404).
func TestMapNestedArrayKeysPrintAndCopy(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type K struct{ x int }

func main() {
	grid := map[[2][2]K]int{{{{1}, {2}}, {{3}, {4}}}: 9}
	fmt.Println(grid)
	k := [1]K{{1}}
	copies := map[[1]K]int{}
	copies[k] = k[0].x * 10
	k[0].x = 2
	fmt.Println(copies)
}
`)
	for _, want := range []string{
		"format!(\"[{}]\", __key.iter().map(|__key_row_0| format_slice_values(&__key_row_0[..])).collect::<Vec<_>>().join(\" \"))",
		".each_ref().map(|__go_elem| __go_elem.__go_value_clone())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "format_map(&grid") {
		t.Fatalf("the nested array key should not print through format_map:\n%s", rust)
	}
}
