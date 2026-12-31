package main

import "fmt"

type point struct{ x, y int }

func main() {
	a := point{1, 2}
	x := &a.x
	b := a
	*x = 3
	b.y = 4
	fmt.Println(a.x, a.y, b.x, b.y, *x)
	y := &b.x
	*y += 10
	fmt.Println(a.x, b.x, *x, *y)
}
