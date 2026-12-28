package main

import "fmt"

func find(grid [][]int, want int) (row, column int, found bool) {
search:
	for i, line := range grid {
		for j, n := range line {
			if n == want {
				row, column, found = i, j, true
				break search
			}
		}
	}
	return
}

func primes(limit int) []int {
	var all []int
next:
	for n := 2; n < limit; n++ {
		for _, p := range all {
			if n%p == 0 {
				continue next
			}
		}
		all = append(all, n)
	}
	return all
}

func size(n int) string {
	text := ""
	switch {
	case n > 100:
		text += "very "
		fallthrough
	case n > 10:
		text += "big"
	default:
		text += "small"
	}
	return text
}

func countDown(n int) {
again:
	fmt.Print(n, " ")
	n--
	if n > 0 {
		goto again
	}
	fmt.Println("done")
}

func main() {
	fmt.Println(find([][]int{{1, 2}, {3, 4}}, 3))
	fmt.Println(find(nil, 3))
	fmt.Println(primes(20))
	fmt.Println(size(5), size(50), size(500))
	countDown(3)
}
