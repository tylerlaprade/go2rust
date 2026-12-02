package main

import "fmt"

// One call's results passed as the arguments of a call whose parameters
// are interfaces are boxed, through a declared function and a function
// value.

func pair() (int, int) { return 3, 4 }

func show(a any, b int) { fmt.Println(a, b) }

func main() {
	show(pair())
	f := func(a any, b int) { fmt.Println("f", a, b) }
	f(pair())
	g := func(a, b any) { fmt.Println("g", a, b) }
	g(pair())
}
