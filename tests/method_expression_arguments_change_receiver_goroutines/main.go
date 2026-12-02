package main

import "fmt"

// A method expression's receiver argument is read after its other
// arguments' calls, so an argument may change the receiver through a
// closure first. Go leaves this order unspecified; the fixture checks the
// order gc uses, which the translation follows.

type R struct{ n int }

func (r R) Times(k int) int { return r.n * k }

func (r *R) Add(k int) int { r.n += k; return r.n }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	r := R{n: 3}
	change := func() int { r.n = 7; return 2 }
	fmt.Println(R.Times(r, change()))
	r = R{n: 3}
	replace := func() int { r = R{n: 5}; return 3 }
	fmt.Println(R.Times(r, replace()))
	bump := func() int { r.n += 10; return 1 }
	fmt.Println((*R).Add(&r, bump()), r.n)
}
