package main

import "fmt"

type point struct {
	x, y int
}

type shape interface {
	area() int
}

type square struct {
	side int
}

func (s square) area() int { return s.side * s.side }

func same(a, b any) bool {
	return a == b
}

func main() {
	p, q := point{1, 2}, point{1, 2}
	fmt.Println(p == q, p != point{2, 1})

	row := [3]int{1, 2, 3}
	fmt.Println(row == [3]int{1, 2, 3}, row != [3]int{3, 2, 1})

	var s shape
	fmt.Println(s == nil)
	s = square{2}
	fmt.Println(s == square{2}, s != square{3})
	fmt.Println(same(1, 1), same(1, "1"), same(p, q))

	fmt.Println("apple" < "banana", "apple" == "apple")

	visited := map[point]bool{p: true}
	fmt.Println(visited[q], visited[point{}])

	var names []string
	var ages map[string]int
	fmt.Println(names == nil, ages == nil, len(names), len(ages))

	yes, no := true, false
	fmt.Println(yes != no, &p == &q)
}
