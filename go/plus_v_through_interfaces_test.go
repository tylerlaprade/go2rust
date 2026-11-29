package main

import (
	"strings"
	"testing"
)

// TestPlusVReachesStructsInInterfaces checks that %+v of an interface value
// sets the flag format_any reads, that format_any's struct cases print the
// field names under it, and that a struct's interface field passes %+v on
// (#330).
func TestPlusVReachesStructsInInterfaces(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Point struct{ X, Y int }

type R struct{ V any }

func main() {
	var x any = Point{1, 2}
	fmt.Printf("%+v %+v\n", x, R{x})
}
`)
	for _, want := range []string{
		"go_format_plus(true, || ",
		`if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }`,
		"go_format_plus(__go_plus, || format!(",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
