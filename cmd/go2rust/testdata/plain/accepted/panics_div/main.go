package main

import (
	"fmt"
)

func d(a, b int) int { return a / b }
func main() {
	fmt.Println("before", d(1, 1))
	fmt.Println(d(1, 0))
}
