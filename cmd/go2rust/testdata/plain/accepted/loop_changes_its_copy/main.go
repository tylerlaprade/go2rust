package main

import "fmt"

type cell struct{ at, seen int }

func main() {
	cells := []cell{{1, 0}, {2, 0}}
	for i, c := range cells {
		c.seen = i + c.at
		fmt.Println(i, c.at, c.seen, cells[i].seen)
	}
	counts := map[string]int{"only": 6}
	for name, n := range counts {
		n++
		fmt.Println(name, n, counts[name])
	}
	for _, n := range counts {
		n *= 2
		fmt.Println(n, counts["only"])
	}
}
