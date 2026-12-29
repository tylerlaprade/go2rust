package main

import "fmt"

type Cursor struct {
	at   int
	path [3]int
}

type Board struct {
	cells [3][3]int
	pick  Cursor
}

func step(what string, n int) int {
	fmt.Println(what, n)
	return n
}

func pair(n int) (int, int) { return n + 1, n + 2 }

func triple() [3]int { fmt.Println("triple"); return [3]int{2, 1, 0} }

func rotate(b Board) Board {
	b.pick.at, b.cells[b.pick.at][b.pick.path[b.pick.at]] = 2, 7
	b.pick.path[b.pick.at], b.pick.at = b.pick.at, b.pick.path[b.pick.at]
	return b
}

func main() {
	a := [4]int{1, 2, 3, 0}
	a[0], a[a[0]], a[a[a[0]]] = 3, 8, 9
	fmt.Println(a[0], a[1], a[2], a[3])

	a = [4]int{1, 2, 3, 0}
	a[a[0]], a[0] = a[0], a[a[0]]
	fmt.Println(a[0], a[1], a[2], a[3])

	a = [4]int{1, 2, 3, 0}
	a[a[3]], a[a[1]] = pair(a[0])
	fmt.Println(a[0], a[1], a[2], a[3])

	i := 1
	i, a[a[i]%4], a[i] = 3, i, a[i]+step("value", 10)
	fmt.Println(i, a[0], a[1], a[2], a[3])

	a[step("first", 1)], a[step("second", 2)] = step("third", 5), step("fourth", 6)
	fmt.Println(a[0], a[1], a[2], a[3])

	a[triple()[0]], a[triple()[1]] = a[triple()[1]], a[triple()[0]]
	fmt.Println(a[0], a[1], a[2], a[3])

	b := rotate(Board{pick: Cursor{1, [3]int{2, 0, 1}}})
	for _, row := range b.cells {
		fmt.Println(row[0], row[1], row[2])
	}
	fmt.Println(b.pick.at, b.pick.path[0], b.pick.path[1], b.pick.path[2])

	c := Cursor{1, [3]int{2, 0, 1}}
	d := c
	c, d.path[c.path[0]], c.path[d.at] = Cursor{at: 9}, c.at, d.path[0]
	fmt.Println(c.at, c.path[0], c.path[1], c.path[2], d.at, d.path[0], d.path[1], d.path[2])

	c.at, c.path[c.path[1]] = pair(c.at)
	fmt.Println(c.at, c.path[0], c.path[1], c.path[2])
	x, y := 1, 2
	x, a[a[x]&3], y = y, x, a[a[y]&3]
	fmt.Println(x, y, a[0], a[1], a[2], a[3])
	for i, a[a[0]&1] = 0, 1; i < 2; i, a[a[i]&3] = i+1, i {
		fmt.Println(i, a[0], a[1], a[2], a[3])
	}
	var past [2]int
	far := 5
	past[0], past[far] = 1, 2
	fmt.Println("not reached", past[0])
}
