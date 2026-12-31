package main

import (
	"fmt"
	"strconv"
)

func main() {
	seen := map[string]int{}
	for i := 0; i < 2; i++ {
		word := strconv.Itoa(i)
		seen[word]++
	}
	fmt.Println(len(seen))
}
