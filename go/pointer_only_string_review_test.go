package main

import (
	"strings"
	"testing"
)

// The rows of an exported [][]*Item field, where only *Item has String,
// print through String, as a []*Item field's elements do.
func TestNestedPointerSliceFieldPrintsThroughPointerString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Item struct{ N int }

func (i *Item) String() string { return fmt.Sprint("item", i.N) }

type Grid struct{ Rows [][]*Item }

func main() {
	fmt.Println(Grid{})
}
`)
	if !strings.Contains(rust, "format_nested_slice_wrapped_text(&self.rows, Item::__go_pointer_text)") {
		t.Fatalf("Rows should print through Item::__go_pointer_text:\n%s", rust)
	}
}

// A generic type's pointer text is reached through a qualified path, as
// Box<i64>::__go_pointer_text is no Rust path.
func TestGenericPointerOnlyStringUsesAQualifiedPath(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Box[T any] struct{ V T }

func (b *Box[T]) String() string { return fmt.Sprint("box ", b.V) }

func main() {
	var s fmt.Stringer = &Box[int]{7}
	fmt.Println(s)
}
`)
	if !strings.Contains(rust, ">::__go_pointer_text") || strings.Contains(rust, "<i64>::__go_pointer_text") {
		t.Fatalf("Box[int]'s pointer text should be reached through <Box<i64>>:::\n%s", rust)
	}
}

// A pointer whose String returns a defined string type is no fmt.Stringer:
// held in an interface, it prints as & and the value, not through String.
func TestPointerStringReturningADefinedStringPrintsItsValueFromAny(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Label string

type Tags []int

func (t *Tags) String() Label { return "tags" }

func main() {
	fmt.Println(any(&Tags{1}))
}
`)
	if !strings.Contains(rust, `format!("&{}", __pointee)`) {
		t.Fatalf("*Tags should print as & and its value:\n%s", rust)
	}
}
