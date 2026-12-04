package main

import (
	"strings"
	"testing"
)

// errors.Is asks each error in the chain whose type has an Is(error) bool
// method, as Go's does (#621).
func TestErrorsIsCallsIsMethods(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

var ErrClient = errors.New("client")

type HTTPError struct{ Code int }

func (e *HTTPError) Error() string { return fmt.Sprint(e.Code) }

func (e *HTTPError) Is(target error) bool { return target == ErrClient && e.Code < 500 }

func main() {
	err := fmt.Errorf("get: %w", &HTTPError{404})
	fmt.Println(errors.Is(err, ErrClient))
}
`)
	for _, want := range []string{
		"fn go_error_is_method(e: &Rc<dyn StdError>, target: &Rc<dyn StdError>) -> bool {",
		"if let Some(__v) = e.downcast_ref::<HTTPError>() { if __v.is(Rc::new(RefCell::new(Some(target.clone())))) { return true; } }",
		"|| go_error_is_method(e, &target)",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
