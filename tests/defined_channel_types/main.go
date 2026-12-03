package main

import "fmt"

// A defined channel type with no methods holds the channel itself, as chan
// T does: made, declared, converted, passed, stored and compared alike.
type Results chan int

type Done chan struct{}

type In <-chan int

type Box struct {
	name string
	ch   Results
}

type Plain struct {
	ch chan int
}

func worker(n int, out Results, done Done) {
	out <- n * n
	done <- struct{}{}
}

func drain(c chan int) int {
	sum := 0
	for v := range c {
		sum += v
	}
	return sum
}

func readOnly(in In) int { return <-in }

func describe(a any) string {
	switch v := a.(type) {
	case Results:
		return fmt.Sprint("Results ", cap(v))
	default:
		return "other"
	}
}

func main() {
	out := make(Results, 3)
	done := make(Done)
	for i := 1; i <= 3; i++ {
		go worker(i, out, done)
	}
	for i := 0; i < 3; i++ {
		<-done
	}
	close(out)
	fmt.Println(drain(out))

	d := Results(make(chan int, 3))
	var plain chan int = d
	plain <- 2
	back := chan int(d)
	back <- 3
	var zero Results
	fmt.Println(len(d), cap(d), zero == nil, d != nil)
	close(d)
	sum := 0
	for v := range d {
		sum += v
	}
	fmt.Println(sum)

	b := Box{name: "b", ch: make(Results, 1)}
	b.ch <- 7
	fmt.Println(<-b.ch, b == Box{name: "b", ch: b.ch}, b == Box{name: "b"})
	p, q := Plain{}, Plain{}
	fmt.Println(p == q)

	src := make(chan int, 1)
	src <- 9
	fmt.Println(readOnly(src))

	m := map[string]Results{"a": make(Results, 1)}
	m["a"] <- 4
	fmt.Println(<-m["a"])

	x, y := make(Results, 1), make(Results, 1)
	y <- 5
	select {
	case v := <-x:
		fmt.Println("x", v)
	case v := <-y:
		fmt.Println("y", v)
	}

	fmt.Println(describe(x), describe(5))
	c, ok := any(make(Results, 2)).(Results)
	c <- 3
	fmt.Println(ok, <-c)

	seen := map[any]string{x: "x", y: "y"}
	fmt.Println(len(seen), seen[x], seen[y])
}
