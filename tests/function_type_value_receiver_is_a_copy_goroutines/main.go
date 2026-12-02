package main

import "fmt"

// A method of a defined function type with a value receiver has its own
// copy of the function: assigning the receiver leaves the caller's, and a
// method value's saved receiver, alone.

type F func() int

func (f F) Run() int {
	n := f()
	f = nil
	return n
}

func (f F) Swap(g F) int {
	before := f()
	f = g
	return before*10 + f()
}

// Rebind takes a method value of the receiver it has just assigned.
func (f F) Rebind(g F) func() int {
	f = g
	return f.Run
}

type runner interface{ Run() int }

// pick returns f in an interface, parenthesized, and a closure that
// assigns f afterwards.
func pick(f F) (runner, func()) {
	return (f), func() { f = func() int { return 0 } }
}

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	f := F(func() int { return 4 })
	saved := f.Run
	fmt.Println(saved(), saved())
	fmt.Println(f.Run(), f.Run(), f != nil)
	g := F(func() int { return 7 })
	sw := f.Swap
	fmt.Println(sw(g), sw(g), f.Swap(g), f())
	fmt.Println(f.Rebind(g)(), f())
	r, reassign := pick(f)
	reassign()
	fmt.Println(r.Run())
}
