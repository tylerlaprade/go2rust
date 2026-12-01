package main

import (
	"strings"
	"testing"
)

// A pointer whose String reads the pointee again through another pointer
// prints from a copy of the pointee taken with its cell's lock released
// (#539, pointer_string_reads_pointee_again).
func TestPointerPrintsFromACopyOfThePointee(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Meter struct{ N int }

var current *Meter

func (m Meter) String() string { return fmt.Sprintf("meter %d of %d", m.N, current.N) }

type Shower interface{ String() string }

func main() {
	m := Meter{4}
	current = &m
	shown := current
	fmt.Println(any(shown))
	fmt.Println(shown)
	var s fmt.Stringer = shown
	fmt.Println(s)
	var sh Shower = shown
	fmt.Println(sh)
}
`)
	for _, want := range []string{
		// format_any's case for *Meter.
		`match { let __pointee = (*v.borrow()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() }`,
		// fmt.Println(shown).
		`{ let __text = match { let __pointee = (*shown.borrow()).clone(); __pointee } { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }`,
		// fmt.Stringer's text.
		"let __pointee = (*text.borrow()).clone(); __pointee.as_ref().map(|__v| __v.to_string())",
		// Shower's pointer wrapper.
		"let __pointee = (*self.0.borrow()).clone();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "match (*v.borrow()).as_ref() { Some(__pointee)") {
		t.Fatalf("a case formats the pointee under its cell's lock:\n%s", rust)
	}
}
