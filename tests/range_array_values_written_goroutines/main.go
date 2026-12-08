// The value variable of a range over arrays is a copy of the element: a
// write to one of its elements, row[i]++ or a[0] = v, changes the copy and
// leaves the ranged slice or array as it was.
package main

import (
	"fmt"
	"sync"
)

type P struct {
	X    int
	Tags [2]string
}

func main() {
	arrs := [][2]int{{1, 2}, {3, 4}}
	for _, a := range arrs {
		a[0] = 100
		fmt.Print(a, " ")
	}
	ps := []P{{X: 1}, {X: 2}}
	for _, p := range ps {
		p.X *= 10
		p.Tags[1] = "t"
		fmt.Print(p, " ")
	}
	grid := [2][3]int{{1, 2, 3}, {4, 5, 6}}
	for i, row := range grid {
		row[i]++
		fmt.Print(row, " ")
	}
	m := map[string][2]int{"k": {7, 8}}
	for k, v := range m {
		v[1] = 0
		fmt.Print(k, v, " ")
	}
	fmt.Println()
	fmt.Println(arrs, ps, grid, m)

	var wg sync.WaitGroup
	sums := make([]int, len(arrs))
	for i, a := range arrs {
		a[1] += i
		wg.Add(1)
		go func() {
			defer wg.Done()
			sums[i] = a[0] + a[1]
		}()
	}
	wg.Wait()
	fmt.Println(sums, arrs)
}
