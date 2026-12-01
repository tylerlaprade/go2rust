package main

import (
	"fmt"
	"strings"
)

// A method expression called directly calls the method on its first
// argument, as a method expression bound to a variable does.

type R struct{ n int }

func (r R) Times(a int) int { return r.n * a }

func (r *R) Add(a int) { r.n += a }

func (r R) String() string { return fmt.Sprint("R", r.n) }

type Named interface{ String() string }

type Outer struct{ R }

type Counter struct{ n int }

func (r R) Bump(c *Counter) { c.n += r.n }

func pair() (R, int) { return R{3}, 4 }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	r := R{2}
	fmt.Println(R.Times(r, 3))
	(*R).Add(&r, 5)
	fmt.Println(r.n, (*R).Times(&r, 2), R.String(r))
	f := R.Times
	fmt.Println(f(r, 10))
	var n Named = r
	fmt.Println(Named.String(n), fmt.Stringer.String(n))
	o := Outer{R{4}}
	fmt.Println(Outer.Times(o, 2), strings.ToUpper(R.String(o.R)))
	(*Outer).Add(&o, 1)
	fmt.Println(o.n)
	// A pointer to a slice element passed on to the method, and a call's
	// two results passed as the receiver and the argument.
	cs := []Counter{{1}, {2}}
	r.Bump(&cs[0])
	R.Bump(r, &cs[1])
	x := R.Times(pair()) + 1
	if R.Times(pair()) > x-2 {
		fmt.Println(cs, x, f(pair()), strings.Repeat("*", R.Times(pair())))
	}
}
