// recover() gives back the value a function panicked with: a pointer to a
// struct, an error, a struct, a number, a string and a wrapped error each
// come back as themselves, so a type assertion on them finds them.
package main

import (
	"errors"
	"fmt"
)

type ParseError struct{ Line int }

func (e *ParseError) Error() string { return fmt.Sprint("line ", e.Line) }

type T struct{ A int }

func try(f func()) (r any) {
	defer func() { r = recover() }()
	f()
	return nil
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	r := try(func() { panic(&ParseError{3}) })
	pe, ok := r.(*ParseError)
	fmt.Println(pe, ok)
	r = try(func() { panic(errors.New("plain")) })
	e, ok := r.(error)
	fmt.Println(e, ok)
	r = try(func() { panic(T{7}) })
	t, ok := r.(T)
	fmt.Println(t, ok)
	r = try(func() { panic(42) })
	n, ok := r.(int)
	fmt.Println(n, ok)
	r = try(func() { panic("text") })
	s, ok := r.(string)
	fmt.Println(s, ok)
	r = try(func() { panic(fmt.Errorf("wrapped: %w", errors.New("inner"))) })
	fmt.Println(r, errors.Unwrap(r.(error)))
}
