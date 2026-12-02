package main

import "fmt"

// A package-level variable passed by value gives the function a copy: what
// the function does to its parameter, and what anything does to the
// variable while the function runs, stays apart. The goroutine makes every
// variable live behind a lock.

type Point struct{ X, Y int }

var items = []int{1, 2}
var grid = [2]int{3, 4}
var origin = Point{5, 6}
var count = 7
var names = map[string]int{"a": 1}

func resetAndLen(x []int) int {
	x[0] = 50
	items = nil
	return len(x)
}

func bumpGrid(g [2]int) int {
	g[0] = 30
	grid[1] = 40
	return g[0] + g[1]
}

func movePoint(p Point) Point {
	p.X = 9
	origin.Y = 60
	return p
}

func bumpCount(c int) int {
	c++
	count = 70
	return c
}

// A map is a reference: the function and the variable share its entries.
func addName(m map[string]int) int {
	m["b"] = 2
	return len(names)
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	kept := items
	fmt.Println(resetAndLen(items), items == nil, kept)
	fmt.Println(bumpGrid(grid), grid)
	fmt.Println(movePoint(origin), origin)
	fmt.Println(bumpCount(count), count)
	fmt.Println(addName(names), len(names))
}
