// errors.ErrUnsupported is a sentinel of the errors package, which is not
// translated from source: it must be a real error, not nil, and every read
// must be the same error so errors.Is and == work.
package main

import (
	"errors"
	"fmt"
)

func main() {
	err := fmt.Errorf("open x: %w", errors.ErrUnsupported)
	fmt.Println(err)
	fmt.Println(errors.Is(err, errors.ErrUnsupported), errors.ErrUnsupported == nil)
	fmt.Println(errors.Is(nil, errors.ErrUnsupported))
}
