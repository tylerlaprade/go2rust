package main

import "fmt"

func fill(by int) []int {
	s := make([]int, 5)
	for i := 0; i < len(s); i++ {
		s[i] = i * by
	}
	for i := 1; i < len(s); i++ {
		s[i] += s[i-1]
		s[i] %= 100
	}
	return s
}

func main() {
	at, across := 1, 2
	names := []string{"a", "b"}
	names[at] = names[0] + "c"
	names[at] += names[at]
	sums := []float64{1, 2, 3}
	sums[across] += float64(at) / 4
	sums[len(sums)-across] = 7
	total := map[string]int{"a": 1}
	places := fill(60)
	places[at] = total["a"] + len(names)
	places[across]--
	var small [3]uint8
	small[at] -= 1
	small[across] = small[at] << 1
	var grid [2][3]int
	grid[at][across] = places[0] + at
	grid[0][at] -= grid[at][across]
	grid[at][at] /= at
	fmt.Println(names[0], names[1], sums[1], sums[2], places[0], places[1], places[2], places[4])
	fmt.Println(small[0], small[1], small[2], grid[0][1], grid[1][1], grid[1][2])
}
