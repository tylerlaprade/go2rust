package main

import (
	"fmt"
	"strings"
)

// A type declared with the blank name declares nothing a program can use;
// it may still mention an import, as type _ strings.Builder does.

type _ int

type _ strings.Builder

type (
	_     struct{ x int }
	Point struct{ X, Y int }
)

func local() (_ [2]int) {
	type _ int
	return
}

func main() {
	fmt.Println(Point{1, 2}, local())
}
