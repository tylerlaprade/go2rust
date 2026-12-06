// An error received from a channel, <-errs, is an error like any other:
// errors.Is, errors.As, errors.Unwrap and %T take it directly.
package main

import (
	"errors"
	"fmt"
	"io"
)

type codeError struct{ code int }

func (e *codeError) Error() string { return fmt.Sprintf("code %d", e.code) }

func main() {
	errs := make(chan error, 4)
	errs <- io.EOF
	errs <- fmt.Errorf("reading header: %w", io.ErrUnexpectedEOF)
	errs <- &codeError{404}
	errs <- nil
	fmt.Println(errors.Is(<-errs, io.EOF))
	fmt.Println(errors.Unwrap(<-errs) == io.ErrUnexpectedEOF)
	var ce *codeError
	fmt.Println(errors.As(<-errs, &ce), ce.code)
	fmt.Printf("%T %v\n", <-errs, nil)
	errs <- errors.New("last")
	fmt.Printf("%T\n", <-errs)
}
