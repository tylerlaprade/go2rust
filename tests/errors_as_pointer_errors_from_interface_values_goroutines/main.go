// errors.As finds a *T error that reached its error value through an
// interface value: r.(error) of an any holding &T{}, and recover().(error)
// after panic(&T{}). The target takes the pointer itself. The goroutine
// makes the program use thread-safe cells.
package main

import (
	"errors"
	"fmt"
)

type ValidationError struct {
	Field string
}

func (e *ValidationError) Error() string { return "invalid " + e.Field }

type CodeError struct{ Code int }

func (e CodeError) Error() string { return fmt.Sprint("code ", e.Code) }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	original := &ValidationError{"age"}
	var r any = original
	err, ok := r.(error)
	var ve *ValidationError
	fmt.Println(ok, err, errors.As(err, &ve), ve != nil && ve.Field == "age", ve == original)
	wrapped := fmt.Errorf("checking: %w", err)
	var again *ValidationError
	fmt.Println(errors.As(wrapped, &again), again == original, errors.Is(wrapped, original))
	var r2 any = CodeError{7}
	err2 := r2.(error)
	var ce CodeError
	fmt.Println(errors.As(err2, &ce), ce.Code, errors.Is(err2, CodeError{7}))
	func() {
		defer func() {
			if e, ok := recover().(error); ok {
				var v *ValidationError
				fmt.Println("recovered", e, errors.As(e, &v))
			}
		}()
		panic(&ValidationError{"name"})
	}()
}
