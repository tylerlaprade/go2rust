package main

import (
	"strings"
	"testing"
)

// An interface parameter a function literal captures gets a cell of its own
// holding the caller's value, so h = mw(h) after the middleware's closure
// captured its next handler doesn't make next the wrapper itself; one the
// body only reads shares the caller's cell.
func TestCapturedInterfaceParameterGetsItsOwnCell(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Handler interface{ Serve() string }

type HandlerFunc func() string

func (f HandlerFunc) Serve() string { return f() }

func wrap(next Handler) Handler {
	return HandlerFunc(func() string { return "w(" + next.Serve() + ")" })
}

func show(h Handler) string { return h.Serve() }

func fail(err error) func() error { return func() error { return err } }

func main() {
	var h Handler = HandlerFunc(func() string { return "core" })
	h = wrap(h)
	fmt.Println(show(h), fail(nil)() == nil)
}
`)
	for _, want := range []string{
		"let mut next = Rc::new(RefCell::new((*next.borrow()).clone()));",
		"let mut err = Rc::new(RefCell::new((*err.borrow()).clone()));",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "let mut h = Rc::new(RefCell::new((*h.borrow()).clone()));") {
		t.Fatalf("a parameter only read should share the caller's cell:\n%s", rust)
	}
}
