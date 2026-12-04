package main

import (
	"strings"
	"testing"
)

// A struct field of a slice type given m[k], m a map of slices, takes a
// header of its own from the entry's cell, as it does from a variable.
func TestStructFieldFromMapEntryOfSliceCopiesTheHeader(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Group struct {
	Name    string
	Members []string
}

func main() {
	m := map[string][]string{"red": {"ann"}}
	g := Group{"red", m["red"]}
	fmt.Println(g.Members)
}
`)
	want := "members: { let __slice_header = GoSliceHeader::go_slice_header(&({ let __map_holder = m.clone();"
	if !strings.Contains(rust, want) {
		t.Fatalf("expected %q in:\n%s", want, rust)
	}
}
