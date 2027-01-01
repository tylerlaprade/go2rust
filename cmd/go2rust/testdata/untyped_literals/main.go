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
	pointersToMaps()
	fmt.Println(trace)
	fmt.Println(caught(func() { indexed(nil) }))
	fmt.Println(trace)
}

func caught(f func()) (r any) {
	defer func() { r = recover() }()
	f()
	return "no panic"
}

type box struct{ m *names }

func pointersToMaps() {
	x := 1
	bump := func() int { x++; return x }
	list := []*map[int]int{{x: bump(), 7: 7}, {x: x}}
	fmt.Println(*list[0], *list[1])
	byName := map[string]*names{"m": {"x": bump(), "after": x}}
	fmt.Println(*byName["m"])
	array := [1]*names{{"x": bump()}}
	fmt.Println(*array[0])
	b := box{&names{"x": bump()}}
	fmt.Println(*b.m)
}
