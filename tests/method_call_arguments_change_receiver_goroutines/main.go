package main

import "fmt"

// A method call's arguments run before the method does, and may change its
// receiver through a closure: the receiver's cell is not held while they
// run.

type R struct{ n int }

func (r R) Times(k int) int { return r.n * k }

func (r *R) Add(k int) int { r.n += k; return r.n }

type count int

func (c count) Plus(k int) int { return int(c) + k }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	r := R{n: 3}
	change := func() int { r.n = 7; return 2 }
	fmt.Println(r.Times(change()))
	r = R{n: 3}
	replace := func() int { r = R{n: 5}; return 3 }
	fmt.Println(r.Times(replace()))
	bump := func() int { r.n += 10; return 1 }
	fmt.Println(r.Add(bump()), r.n)
	p := &r
	fmt.Println(p.Add(bump()), r.n)

	c := count(1)
	more := func() int { c = 40; return 2 }
	fmt.Println(c.Plus(more()))
}
