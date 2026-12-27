package main

import "fmt"

type point struct{ x, y int }

type line struct {
	from, to point
	tag      *point
}

type names map[string]int

type path []point

func (p path) add(q point) path { return append(p, q) }

func length(ps ...point) int { return len(ps) }

func show(what string, v any) { fmt.Printf("%s: %+v\n", what, v) }

var trace []string

func step(name string, n int) int {
	trace = append(trace, name)
	return n
}

func main() {
	declared()
	passed()
	compared()
	inOrder()
	fmt.Println(trace)
	fmt.Println(caught(func() { indexed(nil) }))
	fmt.Println(trace)
}

func caught(f func()) (r any) {
	defer func() { r = recover() }()
	f()
	return "no panic"
}
