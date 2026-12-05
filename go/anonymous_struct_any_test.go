package main

import (
	"strings"
	"testing"
)

// A type switch case of an anonymous struct type can come before any literal
// of the type names its struct, and a literal boxed as an element of a []any
// was registered with the any helpers before it was named. %T of one printed
// the Rust trait object.
func TestAnonymousStructsInInterfacesAreNamedFirst(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func describe(v any) string {
	switch t := v.(type) {
	case struct{ A int }:
		return fmt.Sprintf("anon A=%d", t.A)
	}
	return "other"
}

func main() {
	vals := []any{struct{}{}, struct{ A int }{2}}
	for _, v := range vals {
		fmt.Println(describe(v))
		fmt.Printf("%T\n", v)
	}
}
`)
	if strings.Contains(rust, "unknown struct") {
		t.Fatalf("the type switch case should name its struct:\n%s", rust)
	}
	start := strings.Index(rust, "fn go_any_try_clone(")
	if start < 0 {
		t.Fatalf("expected the any clone helper:\n%s", rust)
	}
	helper := rust[start:]
	helper = helper[:strings.Index(helper, "\n}\n")]
	for _, name := range []string{"AnonymousStruct1", "AnonymousStruct2"} {
		if !strings.Contains(helper, "downcast_ref::<"+name+">()") {
			t.Fatalf("the clone helper should copy %s:\n%s", name, helper)
		}
	}
	if !strings.Contains(rust, `"struct { A int }"`) || !strings.Contains(rust, `"struct {}"`) {
		t.Fatalf("%%T should spell the anonymous struct types:\n%s", rust)
	}
}
