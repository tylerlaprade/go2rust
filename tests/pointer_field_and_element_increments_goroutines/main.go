package main

import "fmt"

// Incrementing, and assigning with an operator, through a pointer held in
// a field, an element or a variable whose address is taken.

type S struct {
	f    *int
	name *string
}

type T struct{ s S }

type Counter struct{ hits *int }

func (c *Counter) Hit() { *c.hits++ }

func (c Counter) Add(n int) { *c.hits += n }

func next() int { return 2 }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	x := 10
	label := "a"
	s := S{&x, &label}
	*s.f++
	*s.f += 5
	*s.name += "b"
	t := &T{s}
	*t.s.f--
	*t.s.f *= next()
	*(t.s.f) -= 1
	fmt.Println(x, *s.f, label)

	n := 0
	c := &Counter{&n}
	c.Hit()
	c.Hit()
	c.Add(3)
	fmt.Println(n)

	y := 1
	p := &y
	*p++
	pp := &p
	**pp *= 3
	fmt.Println(y, *p)

	a, b := 1, 2
	ps := []*int{&a, &b}
	*ps[0]++
	*ps[1] += 10
	m := map[string]*int{"k": &a}
	*m["k"] *= 7
	fmt.Println(a, b)
}
