package main

import (
	"strings"
	"testing"
)

// A failed v.(*int) yields a nil *int, a handle of the Rust type i64 (and
// String for *string, f64 for *float64), not of the Go name.
func TestPointerAssertionToABasicTypeNamesItsRustType(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	n, s, f := 4, "x", 2.5
	var a, b, c any = &n, &s, &f
	pi, okI := a.(*int)
	ps, okS := b.(*string)
	pf, okF := c.(*float64)
	_, _, _, _, _, _ = pi, okI, ps, okS, pf, okF
}
`)
	for _, name := range []string{"int", "string", "float64"} {
		if strings.Contains(rust, "None::<"+name+">") {
			t.Fatalf("the nil *%s should not name the Go type:\n%s", name, rust)
		}
	}
	for _, rustName := range []string{"i64", "String", "f64"} {
		if !strings.Contains(rust, "None::<"+rustName+">") {
			t.Fatalf("the nil pointer should be a handle of %s:\n%s", rustName, rust)
		}
	}
}
