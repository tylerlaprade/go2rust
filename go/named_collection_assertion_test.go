package main

import (
	"strings"
	"testing"
)

// v.(names) gives the names value itself, so len reads its .0 directly,
// not through a cell around it (#566). len of an asserted array is a
// constant.
func TestNamedCollectionAssertionIsReadAsItsValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type names []string

type grid [3]int

type table map[string]int

func main() {
	var v, g, m any = names{"a"}, grid{}, table{}
	fmt.Println(len(v.(names)), len(g.(grid)), len(m.(table)))
}
`)
	if strings.Contains(rust, "}).borrow().as_ref().unwrap()).0.clone()") {
		t.Fatalf("the assertion's value should not be read as a cell:\n%s", rust)
	}
	for _, want := range []string{"; __named_slice.0.clone() }", "; __named_map.0.clone() }", "3usize"} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
