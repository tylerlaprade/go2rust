package main

import "fmt"

// A variable declared with a function type and a function literal is a
// variable like any other: it can be called, captured and assigned.

var global func(int) int = func(x int) int { return x * 2 }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	var g func(int) = func(x int) { fmt.Println("g", x) }
	g(1)
	var h func(any, any) = func(a, b any) { fmt.Println("h", a, b) }
	h(2, "three")
	total := 0
	var add func(int) = func(n int) { total += n }
	add(4)
	add(5)
	fmt.Println(total)
	call := func() { g(6) }
	g = func(x int) { fmt.Println("g again", x) }
	call()
	var none func()
	fmt.Println(none == nil, global(7))
}
