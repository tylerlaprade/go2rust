package main

import "fmt"

type week [7]int

func (w *week) raise(day, by int) {
	w[day] += by
}

func (w week) total() int {
	sum := 0
	for _, hours := range w {
		sum += hours
	}
	return sum
}

func main() {
	var hours week
	hours.raise(1, 8)
	hours.raise(2, 6)
	copied := hours
	copied[1] = 0
	fmt.Println(hours.total(), copied.total(), len(hours))

	middle := hours[1:3]
	middle[0]++
	fmt.Println(hours, middle, cap(middle))

	capped := hours[1:3:3]
	capped = append(capped, 100)
	fmt.Println(hours[3], capped, len(capped))

	alone := append(middle[:1:1], 50)
	fmt.Println(middle, alone)

	grid := [2][3]string{{"a", "b", "c"}, {"d", "e", "f"}}
	for i := range grid {
		for j := range grid[i] {
			fmt.Print(grid[i][j], " ")
		}
	}
	fmt.Println()

	at := &grid[1][2]
	*at = "z"
	vowels := [...]rune{'a', 'e', 'i'}
	fmt.Println(grid, string(vowels[:]), [5]int{1: 10, 3: 30})
}
