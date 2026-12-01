package main

import (
	"strings"
	"testing"
)

// A type whose String has a pointer receiver prints its value through its
// Display, and a pointer to it through __go_pointer_text, which calls
// String (#467, value_prints_without_pointer_string).
func TestValueOfAPointerOnlyStringTypePrintsItsValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Item struct{ N int }

func (i *Item) String() string { return fmt.Sprint("item", i.N) }

func main() {
	it := Item{5}
	fmt.Println(it, &it)
	var s fmt.Stringer = &it
	fmt.Println(s, []*Item{&it})
}
`)
	display := rust[strings.Index(rust, "impl std::fmt::Display for Item {"):]
	display = display[:strings.Index(display, "\n}\n")]
	if strings.Contains(display, ".string()") {
		t.Fatalf("Item's Display calls String:\n%s", display)
	}
	for _, want := range []string{
		"pub fn __go_pointer_text(&self) -> String {",
		"Some(__value) => __value.__go_pointer_text()",
		"fmt_Stringer::__go_from_text_cell(",
		"format_slice_wrapped_text(&",
		", Item::__go_pointer_text)",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A struct field holding a pointer whose method set has String prints
// through it, from a copy of the pointee (#551,
// pointer_field_prints_through_its_method).
func TestPointerFieldWithAStringMethodPrintsThroughIt(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Meter struct{ N int }

func (m Meter) String() string { return fmt.Sprintf("meter %d", m.N) }

type Gauge struct{ L int }

func (g *Gauge) String() string { return fmt.Sprintf("gauge %d", g.L) }

type Node struct {
	Next   *Meter
	Level  *Gauge
	hidden *Meter
}

func main() {
	fmt.Println(Node{Next: &Meter{4}, Level: &Gauge{2}})
}
`)
	for _, want := range []string{
		`match { let __pointee = (*self.next.borrow()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() }`,
		`match { let __pointee = (*self.level.borrow()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() }`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	// fmt calls no method on an unexported field, so hidden prints its
	// address.
	if strings.Contains(rust, "(*self.hidden.borrow()).clone(); __pointee }") {
		t.Fatalf("the unexported field should not print through String:\n%s", rust)
	}
}

// A pointer-receiver String that returns a defined string type is not
// fmt.Stringer's, so *T has no text of its own: fmt prints its address.
func TestPointerStringReturningADefinedStringIsNotPointerText(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Label string

type tagged int

func (t *tagged) String() Label { return "label" }

func main() {
	v := tagged(1)
	fmt.Println(v)
}
`)
	if strings.Contains(rust, "__go_pointer_text") {
		t.Fatalf("*tagged should not print through String() Label:\n%s", rust)
	}
}

// A map, slice or array field of pointers whose type's String has a
// pointer receiver prints each pointer through String too.
func TestPointerCollectionFieldsPrintThroughPointerString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Gauge struct{ L int }

func (g *Gauge) String() string { return fmt.Sprintf("gauge %d", g.L) }

type Panel struct {
	ByName map[string]*Gauge
	List   []*Gauge
}

func main() {
	fmt.Println(Panel{})
}
`)
	for _, want := range []string{
		"format_slice_wrapped_text(&self.list, Gauge::__go_pointer_text)",
		"Some(__val) => Gauge::__go_pointer_text(__val)",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A defined slice or array of *T, where only *T has String, prints each
// element through String in its own Display, as a field of that type does.
func TestDefinedPointerCollectionPrintsThroughPointerString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Gauge struct{ L int }

func (g *Gauge) String() string { return fmt.Sprintf("gauge %d", g.L) }

type Gauges []*Gauge

type GaugePair [2]*Gauge

func main() {
	var a any = Gauges{}
	var b any = GaugePair{}
	fmt.Println(a, b)
}
`)
	if got := strings.Count(rust, "format_slice_wrapped_text(&self.0, Gauge::__go_pointer_text)"); got != 2 {
		t.Fatalf("Gauges and GaugePair should print through Gauge::__go_pointer_text, found %d:\n%s", got, rust)
	}
}
