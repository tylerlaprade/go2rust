package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func once(i int) int {
	counts := map[string]int{}
	for j := range 200 {
		word := strings.Repeat("ab", j%7) + strconv.Itoa((i+j)%50)
		counts[word]++
	}
	return len(counts)
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	for i := range n {
		total += once(i)
	}
	fmt.Println(total)
}
