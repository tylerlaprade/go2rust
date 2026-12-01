package main

import (
	"fmt"
	"strings"
)

// A method value or a method expression of a method on a defined function
// type calls the function the receiver held when it was taken.

type Op func(int, int) int

func (o Op) Apply(a, b int) int { return o(a, b) }

func (o Op) Twice(a int) int { return o(o(a, a), a) }

type Handler func(string) string

func (h Handler) Serve(s string) string { return "<" + h(s) + ">" }

type Applier interface{ Apply(a, b int) int }

type server struct {
	handle Handler
	name   string
}

func run(f func(string) string, s string) string { return f(s) }

func opAndArg() (Op, int) { return func(a, b int) int { return a + b }, 5 }

type counter struct{ n int }

func (o Op) Scale(c *counter) { c.n = o(c.n, c.n) }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	add := Op(func(a, b int) int { return a + b })
	f := add.Apply
	twice := add.Twice
	add = func(a, b int) int { return a * b }
	fmt.Println(f(1, 2), twice(3), add.Apply(3, 4))
	g := Op.Apply
	fmt.Println(g(add, 5, 6), Op.Twice(add, 2), Handler.Serve(strings.TrimSpace, " x "))

	srv := server{handle: strings.ToUpper}
	serve := srv.handle.Serve
	srv.handle = strings.ToLower
	fmt.Println(serve("Go"), srv.handle.Serve("Go"), run(serve, "Rust"))
	// A handler that reads its server runs with the server free.
	named := &server{name: "srv"}
	named.handle = func(s string) string { return s + "@" + named.name }
	fmt.Println(named.handle.Serve("req"))

	var ap Applier = add
	applyIt := ap.Apply
	// ap holds a copy of add's function: assigning add again changes
	// neither ap nor the method value taken from it.
	add = func(a, b int) int { return a + b }
	fmt.Println(ap.Apply(2, 5), applyIt(3, 3), add(2, 5))
	ops := []func(int, int) int{add.Apply, Op(func(a, b int) int { return a - b }).Apply}
	for _, op := range ops {
		fmt.Print(op(9, 4), " ")
	}
	fmt.Println()
	// A call's results passed to a method expression of Op, and a pointer
	// to a slice element passed to Op's method.
	fmt.Println(Op.Twice(opAndArg()) + 1)
	cs := []counter{{3}, {4}}
	Op.Scale(add, &cs[1])
	add.Scale(&cs[0])
	fmt.Println(cs)
}
