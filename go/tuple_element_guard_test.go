package main

import (
	"strings"
	"testing"
)

// An element of a parallel short declaration that borrows a variable drops
// the borrow before a later element calls a function, which may assign the
// variable; with no call after it, the element is written as it was.
func TestParallelDeclarationDropsBorrowBeforeLaterCall(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	x := make([]int, 1)
	f := func() int { x = make([]int, 3); return 2 }
	a, b, c := cap(x), f(), cap(x)
	d, e := cap(x), len(x)
	fmt.Println(a, b, c, d, e)
}
`)
	for _, want := range []string{
		"let (mut a, mut b, mut c) = ({ let __tuple_value = Rc::new(RefCell::new(Some((*x.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64))); __tuple_value }, { let __f",
		"(__f)() }, Rc::new(RefCell::new(Some((*x.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64))));",
		"let (mut d, mut e) = (Rc::new(RefCell::new(Some((*x.borrow())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
