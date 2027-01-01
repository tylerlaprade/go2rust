package main

import "fmt"

type spot struct{ x, y int }

func (s spot) into() int { return s.x + s.y }

func at(n int) spot { return spot{n, n} }

var here = at(3)

func main() { fmt.Println(here.into()) }
