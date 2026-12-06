// An error another package wraps with fmt.Errorf("%w") unwraps to the error
// it wrapped: errors.Is finds dep.ErrTooBig in it, and errors.Unwrap gives
// it back, as for an error this package wraps. Each crate has its own copy
// of the wrapping error type, so main's errors.Is does not recognize dep's
// (#633).
package main

import (
	"errors"
	"fmt"

	"example.com/wrappedelsewhere/dep"
)

func main() {
	err := dep.Check(11)
	fmt.Println(err, errors.Is(err, dep.ErrTooBig))
	wrapped := fmt.Errorf("outer: %w", err)
	fmt.Println(wrapped, errors.Is(wrapped, dep.ErrTooBig))
	fmt.Println(errors.Unwrap(err) == dep.ErrTooBig)
}
