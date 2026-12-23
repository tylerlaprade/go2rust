package main

import (
	"errors"
	"fmt"
	"runtime"
)

type shape interface{ Area() float64 }

func catch(f func()) (err error) {
	defer func() { err, _ = recover().(error) }()
	f()
	return nil
}

func describe(err error) string {
	var assertion *runtime.TypeAssertionError
	var nilPanic *runtime.PanicNilError
	switch {
	case errors.As(err, &assertion):
		return "assertion: " + assertion.Error()
	case errors.As(err, &nilPanic):
		return "nil panic: " + nilPanic.Error()
	}
	return "other: " + err.Error()
}

func main() {
	var word any = "word"
	var empty any
	failures := []func(){
		func() { fmt.Println(word.(int)) },
		func() { fmt.Println(word.(shape)) },
		func() { fmt.Println(empty.(string)) },
		func() { panic(nil) },
		func() { fmt.Println([]int{1}[len(word.(string))]) },
	}
	for _, fail := range failures {
		err := catch(fail)
		_, isRuntime := err.(runtime.Error)
		fmt.Printf("%s (%T, runtime.Error: %v)\n", describe(err), err, isRuntime)
	}

	wrapped := fmt.Errorf("handling request: %w", catch(failures[0]))
	fmt.Println(describe(wrapped))
	fmt.Println(new(runtime.PanicNilError), describe(&runtime.PanicNilError{}))

	var pinner runtime.Pinner
	buffer := make([]byte, 4)
	pinner.Pin(&buffer[0])
	pinner.Pin(&word)
	pinner.Unpin()
	fmt.Println(describe(catch(func() { pinner.Pin(7) })))
	fmt.Println(describe(catch(func() { pinner.Pin(nil) })))
	fmt.Println(runtime.NumCgoCall())
}
