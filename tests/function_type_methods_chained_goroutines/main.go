package main

import "fmt"

// Methods of a defined function type called on package-level variables
// and on the function a method returns, and on a variable reassigned
// later (#613).
type F func(int) int

func (f F) Twice(x int) int { return f(f(x)) }
func (f F) Then(g F) F      { return func(x int) int { return g(f(x)) } }

var inc F = func(x int) int { return x + 1 }
var dbl F = func(x int) int { return x * 2 }

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	fmt.Println(inc.Twice(5), inc.Then(dbl)(3), dbl.Then(inc).Twice(1))
	inc = func(x int) int { return x + 10 }
	fmt.Println(inc.Twice(5))
}
