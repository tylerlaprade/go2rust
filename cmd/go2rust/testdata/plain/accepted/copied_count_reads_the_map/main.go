package main

import (
	"fmt"
)

func size(seen map[string]int) int {
	return len(seen)
}

func main() {
	seen := map[string]int{}
	seen["a"] += size(seen)
	fmt.Println(seen["a"])
}
