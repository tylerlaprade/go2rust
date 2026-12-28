package main

import (
	"fmt"
	"os"
	"strconv"
)

func once(i int) int {
	numbers := make([]int, 0, 16)
	for j := range 1000 {
		numbers = append(numbers, i^j)
	}
	sum := 0
	for _, x := range numbers {
		sum += x & 3
	}
	return sum
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	for i := range n {
		total += once(i)
	}
	fmt.Println(total)
}
