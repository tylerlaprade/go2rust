package main

import (
	"strings"
	"testing"
)

// A value ranged out of a channel of error gets a handle of its own, as an
// error variable has, so its uses read it through the handle.
func TestRangeOverAnErrorChannelGivesEachValueAHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func drain(errc <-chan error) {
	for err := range errc {
		fmt.Println(err.Error())
	}
}
`)
	for _, want := range []string{
		"for __iface_value in errc.clone() {",
		"let mut err = Rc::new(RefCell::new(__iface_value));",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A value of a type with an Error method sent on a channel of error is sent
// as the error it converts to.
func TestSendingAConcreteErrorOnAnErrorChannelConvertsIt(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type CodeError struct{ Code int }

func (e *CodeError) Error() string { return "code" }

func send(errc chan<- error) {
	errc <- &CodeError{1}
}
`)
	if !strings.Contains(rust, "let __send_value = { let __err_handle = Rc::new(RefCell::new(Some(") {
		t.Fatalf("the sent value should be the error it converts to:\n%s", rust)
	}
}
