package main

import (
	"strings"
	"testing"
)

// var x int = f() puts the scalar f returns bare into the typed variable's
// cell.
func TestTypedVarTakesBareScalarCall(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func f() int { return 1 }

func main() {
	var x int = f()
	x++
	fmt.Println(x)
}
`)
	if !strings.Contains(rust, "let mut x: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(f())));") {
		t.Fatalf("the typed variable should hold f's result in its cell:\n%s", rust)
	}
}
