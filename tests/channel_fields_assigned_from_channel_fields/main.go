package main

import "fmt"

type Pipe struct {
	in, out chan int
	name    string
}

type Router struct {
	pipes []*Pipe
	def   chan int
}

func main() {
	p := &Pipe{in: make(chan int, 2), name: "a"}
	p.out = p.in
	p.out <- 1
	fmt.Println(<-p.in, p.out == p.in)
	q := Pipe{name: "b"}
	q.in = p.in
	q.out = q.in
	q.in <- 5
	fmt.Println(<-p.out)
	r := &Router{def: make(chan int, 1)}
	r.pipes = append(r.pipes, p, &q)
	r.pipes[1].out = r.def
	r.pipes[1].out <- 9
	fmt.Println(<-r.def, r.pipes[0].in == r.pipes[1].in)
	var c chan int = r.pipes[0].out
	c <- 3
	fmt.Println(<-q.in)
	p.in = nil
	fmt.Println(p.in == nil, p.out == nil)
}
