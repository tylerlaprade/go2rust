package main

import "fmt"

func main() {
	batches := [][]int{{1}, {2, 3}}
	for _, b := range batches {
		b = append(b, 0)
		b[0] *= 10
		fmt.Println(b, len(b))
	}
	fmt.Println(batches)

	// A copy of the row shares its elements until an append moves it.
	grid := [][]string{{"a", "b"}, {"c"}}
	for i, row := range grid {
		r := row
		r[0] = fmt.Sprint(i)
		if i == 0 {
			row = row[:1]
		}
		fmt.Println(r, row, len(grid[i]))
	}
	fmt.Println(grid)
}
