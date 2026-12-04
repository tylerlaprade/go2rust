package main

import (
	"strings"
	"testing"
)

// Arithmetic on a defined integer put into an interface is a new value of
// the type, made from the operands' numbers, not a move out of a borrow.
func TestDefinedIntegerArithmeticBoxed(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Level int

var current Level = 2

func describe(x any) string { return fmt.Sprintf("%v %T", x, x) }

func main() {
	fmt.Println(describe(current + 1))
	items := []any{current * 2}
	fmt.Println(items)
}
`)
	if strings.Contains(rust, "Box::new((*current_1.borrow().as_ref().unwrap()) ") {
		t.Fatalf("boxed the operand read through a borrow:\n%s", rust)
	}
	if strings.Count(rust, "Box::new(Level(Rc::new(RefCell::new(Some(((*(*current_1.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())") != 2 {
		t.Fatalf("expected both boxes to hold a new Level:\n%s", rust)
	}
}
