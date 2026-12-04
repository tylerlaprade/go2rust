package main

import (
	"strings"
	"testing"
)

// %+v reaches a struct in a slice, a map or an array, which print their
// elements with {}: a struct's Display reads go_format_plus's flag as well
// as the alternate flag, and each print sets the flag for its own verb
// (#382), a struct argument inside the scope.
func TestPlusVReachesStructsInCollections(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type P struct{ X, Y int }

type Board struct {
	Items []P
	ByKey map[string]P
}

func main() {
	b := Board{Items: []P{{1, 2}}, ByKey: map[string]P{"k": {3, 4}}}
	fmt.Printf("%+v %v\n", b, b)
}
`)
	for _, want := range []string{
		"let __go_plus = f.alternate() || go_format_plus_active();",
		`go_format_plus(true, || format!("{:#}", (*b.borrow().as_ref().unwrap())))`,
		`go_format_plus(false, || format!("{}", (*b.borrow().as_ref().unwrap())))`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
