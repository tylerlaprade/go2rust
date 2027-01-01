package main

import "fmt"

type point struct{ x, y int }

type label struct {
	name string
	size int
}

func main() {
	a := point{1, 2}
	p := &a
	b := a
	p.x = 3
	b.y = 4
	fmt.Println(a.x, a.y, b.x, b.y, p.x)
	first := label{"one", 1}
	second := first
	second.name = "two"
	fmt.Println(first.name, first.size, second.name, second.size)
}
