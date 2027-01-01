package main

import (
	"fmt"
	"sync"
)

func adjacent(values [][]int, i, j int) int {
	total := 0
	for d := -1; d <= 1; d++ {
		total += values[(i+d+len(values))%len(values)][j]
	}
	return total
}

func totals(values [][]int) [][]int {
	n := len(values)
	out := make([][]int, n)
	var wg sync.WaitGroup
	wg.Add(n)
	for i := range values {
		go func(row int) {
			defer wg.Done()
			out[row] = make([]int, len(values[row]))
			for j := range values[row] {
				out[row][j] = adjacent(values, row, j)
			}
		}(i)
	}
	wg.Wait()
	return out
}

func count(n int) int {
	squares := make([]int, n)
	var wg sync.WaitGroup
	wg.Add(n)
	for i := range n {
		go func() {
			defer wg.Done()
			squares[i] = i * i
		}()
	}
	wg.Wait()
	total := 0
	for _, square := range squares {
		total += square
	}
	return total
}

func main() {
	empty := totals([][]int{})
	one := totals([][]int{{2, 7}})
	several := totals([][]int{{1, 3}, {2, 4}, {3, 5}, {4, 6}})
	fmt.Println(len(empty), one[0][0], one[0][1], several[0][0], several[2][1])
	fmt.Println(count(0), count(1), count(17))
}
