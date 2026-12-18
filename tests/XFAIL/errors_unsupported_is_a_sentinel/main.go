package main

import (
	"errors"
	"fmt"
)

// errors.ErrUnsupported is an error of its own: it wraps, compares and
// matches as one, and a nil error is not it.
func main() {
	err := fmt.Errorf("open x: %w", errors.ErrUnsupported)
	fmt.Println(err)
	fmt.Println(errors.Is(err, errors.ErrUnsupported), errors.ErrUnsupported == nil)
	fmt.Println(errors.Is(nil, errors.ErrUnsupported))
}
