// A parallel short declaration of slice, array and map literals gives each
// variable the literal's collection, which it then reads, appends to,
// indexes and compares, as a declaration of one does. An array literal of
// zero structs only, [2]P{}, is an array of zero structs.
package main

import "fmt"

type P struct{ X int }

func main() {
	a, b := [2]int{1, 2}, []int{3}
	c, d := P{1}, map[string]int{"a": 1}
	e, f := [2]P{}, [1][2]int{}
	b = append(b, a[1])
	d["b"] = len(b)
	e[1].X = 9
	f[0][1] = 5
	fmt.Println(a, b, c, d, e, f)
	x, y := [3]int{1, 2, 3}, [3]int{1, 2, 3}
	fmt.Println(x == y, x != [3]int{})
	seen := map[[3]int]string{x: "first"}
	seen[y] = "second"
	fmt.Println(seen, len(seen))
	g := [3]P{}
	g[2] = c
	g2 := g
	g2[0].X = 4
	fmt.Println(g, g2, len(g))
	rows, cols := [][]string{{"a"}}, []string{}
	rows = append(rows, cols)
	cols = append(cols, "z")
	fmt.Println(rows, cols, len(rows[1]))

	// The same with a goroutine, so every value is behind a lock.
	done := make(chan string)
	go func() {
		p, q := [2]int{5, 6}, map[int]bool{1: true}
		r, s := [2]P{}, []P{{7}}
		r[0] = s[0]
		done <- fmt.Sprint(p == [2]int{5, 6}, q, r, s)
	}()
	fmt.Println(<-done)
}
