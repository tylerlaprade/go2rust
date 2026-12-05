// What recover gives for each kind of panic: runtime errors are error
// values; a *T error panicked with is found by errors.As; strings and other
// values come back as themselves. The last panic ends the program with exit
// status 2. A failed type assertion and a slice's bounds are in
// tests/XFAIL/runtime_error_messages_from_recover (#630).
package main

import (
	"errors"
	"fmt"
	"strconv"
)

type ValidationError struct {
	Field string
	Value any
}

func (e *ValidationError) Error() string {
	return fmt.Sprintf("invalid %s: %v", e.Field, e.Value)
}

func safely(name string, f func()) {
	defer func() {
		r := recover()
		if r == nil {
			fmt.Println(name, "ok")
			return
		}
		if err, ok := r.(error); ok {
			var ve *ValidationError
			if errors.As(err, &ve) {
				fmt.Println(name, "validation:", ve.Field)
				return
			}
			fmt.Println(name, "error:", err)
			return
		}
		fmt.Println(name, "panic:", r)
	}()
	f()
}

func main() {
	xs := []int{1, 2, 3}
	var m map[string]int
	var p *ValidationError
	idx := 5
	safely("index", func() { _ = xs[idx] })
	safely("nilmap", func() { m["a"] = 1 })
	safely("nilptr", func() { _ = p.Field })
	safely("divide", func() { z := 0; _ = 10 / z })
	safely("custom", func() { panic(&ValidationError{"age", -1}) })
	safely("wrapped", func() { panic(fmt.Errorf("ctx: %w", &ValidationError{"name", ""})) })
	safely("string", func() { panic("plain message") })
	safely("int", func() { panic(42) })
	safely("fine", func() {})
	joined := errors.Join(errors.New("first"), nil, &ValidationError{"x", 1.5})
	fmt.Println(joined)
	var ve *ValidationError
	fmt.Println(errors.As(joined, &ve), ve.Value)
	_, err := strconv.ParseInt("99999999999999999999", 10, 64)
	var ne *strconv.NumError
	fmt.Println(errors.As(err, &ne), ne.Func, errors.Is(err, strconv.ErrRange))
	defer fmt.Println("deferred before exit")
	var arr [4]int
	i := 4
	arr[i%len(arr)] = 1
	fmt.Println(arr, xs[len(xs)-1])
	panic(fmt.Sprintf("fatal: %d", len(xs)))
}
