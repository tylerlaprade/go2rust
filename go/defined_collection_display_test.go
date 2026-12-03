package main

import (
	"strings"
	"testing"
)

// A defined map whose values are slices, arrays or structs gets a Display
// that prints as fmt does, so it prints as a slice element or a struct field.
func TestDefinedCompositeMapsGetADisplay(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Point struct{ X, Y int }

type Lists map[string][]int
type Pairs map[string][2]int
type Places map[string]Point
type MoreLists Lists

func main() {
	fmt.Println([]Lists{{"a": nil}}, []Pairs{{"k": {1, 2}}}, []Places{{"p": {1, 2}}})
}
`)
	for _, want := range []string{
		"impl Display for Lists",
		`write!(f, "{}", format_map_nil(&self.0, "[]"))`,
		"impl Display for Pairs",
		"let __map_holder = self.0.clone();",
		"impl Display for Places",
		`write!(f, "{}", format_map(&self.0))`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	// MoreLists has the underlying type of Lists, so it stores the map's
	// handle, as Lists does (#313), and prints the map as Lists does.
	if !strings.Contains(rust, "impl Display for MoreLists {\n    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {\n        write!(f, \"{}\", format_map_nil(&self.0, \"[]\"))") {
		t.Fatalf("MoreLists should print its map as Lists does:\n%s", rust)
	}
}

// A map literal holding a variable of a defined map or slice type stores a
// clone of its newtype, which shares the collection's handle.
func TestMapLiteralClonesDefinedCollectionVariables(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Counts map[string]int
type Ints []int

func main() {
	c := Counts{"a": 1}
	s := Ints{1}
	m := map[string]Counts{"c": c}
	n := map[string]Ints{"s": s}
	fmt.Println(len(m), len(n))
}
`)
	for _, want := range []string{
		"Some((*c.borrow().as_ref().unwrap()).clone())",
		"Some((*s.borrow().as_ref().unwrap()).clone())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A defined collection held in an interface prints through its newtype's
// Display rather than reaching format_any's fallback.
func TestDefinedCollectionsInInterfacesPrintThroughDisplay(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Counts map[string]int
type Ints []int
type Pair [2]int

func show(v any) { fmt.Println(v) }

func main() {
	show(Counts{"a": 1})
	show(Ints{1})
	show(Pair{1, 2})
}
`)
	for _, name := range []string{"Counts", "Ints", "Pair"} {
		if !strings.Contains(rust, "value.downcast_ref::<"+name+">() {\n        format!(\"{}\", v)") {
			t.Fatalf("format_any has no case for %s:\n%s", name, rust)
		}
	}
}

// A defined map of pointers to the program's structs gets a Display, so a
// struct holding one prints, the way the typed print path prints the map.
func TestDefinedMapOfStructPointersGetsADisplay(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Item struct{ Qty int }

type Inventory map[string]*Item

type Holder struct{ inv Inventory }

func main() {
	fmt.Println(Holder{inv: Inventory{"a": {1}}})
}
`)
	if !strings.Contains(rust, "impl Display for Inventory {\n    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {\n        write!(f, \"{}\", format_map(&self.0))") {
		t.Fatalf("Inventory should print through format_map:\n%s", rust)
	}
}

// Every defined map type gets a Display, as a struct holding one prints
// each field through its Display: a map of structs with a String method,
// of defined maps or slices, with struct keys, of struct{} values, and of
// functions, which print as addresses, as fmt prints them.
func TestEveryDefinedMapGetsADisplay(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Value struct{ n int }

func (v Value) String() string { return fmt.Sprint(v.n) }

type Key struct{ x, y int }
type Tags []string

type Section map[string]Value
type Sections map[string]Section
type Index map[string]Tags
type ByKey map[Key]int
type Sets map[string]struct{}
type Funcs map[string]func() int
type Handlers map[string][]func()

type Holder struct {
	S Sections
	I Index
	B ByKey
	E Sets
	F Funcs
	H Handlers
	N map[string]Section
}

func main() {
	h := Holder{S: Sections{"a": {"b": {1}}}}
	fmt.Println(len(h.S))
}
`)
	for _, want := range []string{
		"impl Display for Section {\n    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {\n        write!(f, \"{}\", format_map(&self.0))",
		"impl Display for Sections {\n    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {\n        write!(f, \"{}\", format_map_nil(&self.0, \"map[]\"))",
		"impl Display for Index {\n    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {\n        write!(f, \"{}\", format_map_nil(&self.0, \"[]\"))",
		"impl Display for ByKey {\n    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {\n        write!(f, \"{}\", format_map(&self.0))",
		"impl Display for Sets {\n    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {\n        write!(f, \"{}\", format_map(&self.0))",
		"impl Display for Funcs {",
		`format!("{}:0x{:x}", go_display_value(__k), __v as *const _ as *const () as usize)`,
		"impl Display for Handlers {",
		`unimplemented!("{}", "printing a map of type map[string][]func()")`,
		// A field of a map of them prints a nil one as map[] too.
		`format_map_nil(&self.n, "map[]")`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
