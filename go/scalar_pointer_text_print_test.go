package main

import (
	"strings"
	"testing"
)

// A pointer to a defined scalar whose method set has String, given to fmt
// itself, prints through the method on the pointee, as format_any does
// (#540, scalar_pointer_text_printed_directly).
func TestScalarPointerPrintedDirectlyCallsItsString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type counter int

func (c *counter) String() string { return fmt.Sprint("c", int(*c)) }

func main() {
	k := counter(4)
	fmt.Println(&k)
}
`)
	if !strings.Contains(rust, "{ let __pointer = k.clone(); let v = &__pointer; { let __pointee = (*v.borrow())") {
		t.Fatalf("&k prints through String on k's cell:\n%s", rust)
	}
	if strings.Contains(rust, `format!("{}", k.clone())`) {
		t.Fatalf("&k is not formatted as its cell:\n%s", rust)
	}
}
