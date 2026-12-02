package main

import "fmt"

// recover() gives a runtime error as an error value, as Go's runtime.Error:
// it asserts to error and not to string, and prints its text. A value the
// program panics with is recovered as it was raised. The same program with
// a goroutine, so every value is behind a lock.

func try(name string, f func()) {
	defer func() {
		r := recover()
		err, isErr := r.(error)
		_, isString := r.(string)
		if isErr {
			fmt.Printf("%s: error %q, string %v\n", name, err.Error(), isString)
		} else {
			fmt.Printf("%s: %v, string %v\n", name, r, isString)
		}
		fmt.Println(" printed:", r)
	}()
	f()
}

type point struct{ x int }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	nums := []int{1, 2, 3}
	i := 5
	try("index", func() { _ = nums[i] })
	zero := 0
	try("divide", func() { _ = 10 / zero })
	var m map[string]int
	try("nil map", func() { m["a"] = 1 })
	var p *point
	try("nil pointer", func() { _ = p.x })
	c := make(chan int)
	close(c)
	try("closed channel", func() { close(c) })
	try("string", func() { panic("plain text") })
	try("error", func() { panic(fmt.Errorf("wrapped %d", 7)) })
	try("number", func() { panic(42) })

	try("repanic", func() {
		defer func() {
			if r := recover(); r != nil {
				panic(r)
			}
		}()
		_ = nums[i]
	})
}
