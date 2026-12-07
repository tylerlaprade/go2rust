package main

import (
	"errors"
	"fmt"
	"sync"
)

type Shape interface{ Area() float64 }

type square struct{ side float64 }

func (s square) Area() float64 { return s.side * s.side }

type label string

func attempt(name string, f func()) (err error) {
	defer func() {
		r := recover()
		if r == nil {
			return
		}
		if e, ok := r.(error); ok {
			err = fmt.Errorf("%s: %w", name, e)
			return
		}
		err = fmt.Errorf("%s: non-error panic %v", name, r)
	}()
	f()
	return nil
}

func main() {
	var anyText any = "text"
	var anyNil any
	var shape Shape = square{2}
	var anyLabel any = label("x")
	errs := []error{
		attempt("int", func() { _ = anyText.(int) }),
		attempt("nil", func() { _ = anyNil.(string) }),
		attempt("concrete", func() { _ = anyLabel.(string) }),
		attempt("ok", func() { _ = shape.(square) }),
		attempt("plain", func() { panic("not an error") }),
		attempt("index", func() {
			xs := []int{1}
			i := 3
			_ = xs[i]
		}),
	}
	var wg sync.WaitGroup
	results := make([]error, 2)
	for i, v := range []any{1, 2.5} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			value := v
			results[i] = attempt(fmt.Sprint("goroutine ", i), func() { _ = value.(int) })
		}()
	}
	wg.Wait()
	errs = append(errs, results...)
	for _, err := range errs {
		if err == nil {
			fmt.Println("no panic")
			continue
		}
		fmt.Println(err, errors.Unwrap(err) != nil)
	}
}
