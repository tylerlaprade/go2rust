package main

import (
	"strings"
	"testing"
)

// A slice type declared in a function is declared at the top level, where
// format_any names it, so it prints from an interface (#519).
func TestFunctionLocalSliceTypeIsHoistedAndPrints(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type names []string
	var v any = names{"a", "b"}
	fmt.Println(v)
}
`)
	body := strings.Index(rust, "fn main()")
	decl := strings.Index(rust, "pub struct names(")
	if body < 0 || decl < 0 {
		t.Fatalf("names should be declared:\n%s", rust)
	}
	if end := strings.Index(rust[body:], "\n}\n"); end >= 0 && decl > body && decl < body+end {
		t.Fatalf("names should be declared outside main:\n%s", rust)
	}
	if !strings.Contains(rust, "downcast_ref::<names>()") {
		t.Fatalf("format_any should have a case for names:\n%s", rust)
	}
}

// A slice type that names another type of its function stays in the
// function, where that type is.
func TestFunctionLocalSliceOfALocalTypeStaysInItsFunction(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	type row struct{ A int }
	type rows []row
	rs := rows{{1}}
	_ = rs
}
`)
	body := strings.Index(rust, "fn main()")
	decl := strings.Index(rust, "pub struct rows(")
	if body < 0 || decl < 0 || decl < body {
		t.Fatalf("rows should be declared in main:\n%s", rust)
	}
}

// type numbers base, with base a local alias, is declared with base, which
// is in the function, so numbers stays there too.
func TestFunctionLocalSliceSpelledWithALocalAliasStaysInItsFunction(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	type base = []int
	type numbers base
	ns := numbers{1}
	_ = ns
}
`)
	body := strings.Index(rust, "fn main()")
	decl := strings.Index(rust, "pub struct numbers(")
	if body < 0 || decl < 0 || decl < body {
		t.Fatalf("numbers should be declared in main:\n%s", rust)
	}
}
