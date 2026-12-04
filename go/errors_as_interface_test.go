package main

import (
	"strings"
	"testing"
)

// errors.As with a target of one of the program's interfaces boxes the
// first error in the chain whose type implements it into the target (#628).
func TestErrorsAsInterfaceTargetTriesImplementingTypes(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type temporary interface{ Temporary() bool }

type netErr struct{ msg string }

func (e *netErr) Error() string   { return e.msg }
func (e *netErr) Temporary() bool { return true }

func main() {
	var tmp temporary
	fmt.Println(errors.As(fmt.Errorf("dial: %w", &netErr{"reset"}), &tmp))
}
`)
	for _, want := range []string{
		"for __as_err in go_error_chain(",
		"if let Some(typed_val) = __as_err.downcast_ref::<netErr>() { __as_found = Some(Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn temporary>)))); }",
		"*tmp.borrow_mut() = __as_inner; true",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "errors.As with an interface target is not supported") {
		t.Fatalf("an interface target of the program's own should be lowered:\n%s", rust)
	}
}
