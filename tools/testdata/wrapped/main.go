package main

import (
	"fmt"
	"os"
)

func at(values []int, i int) int { return values[i] }

func main() {
	var values []int
	fmt.Println(
		len(values),
		at(values, len(os.Args)+4),
		at(values, 0),
	)
}
