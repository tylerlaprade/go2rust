package main

import (
	"fmt"
	"math/rand"
)

func sample(first, last int) int {
	return rand.Intn(last-first+1) + first
}

func display(labels []string, count int) {
	printed := make(map[int]bool)
	for i := 0; i < count; i++ {
		position := sample(0, len(labels)-1)
		_, exists := printed[position]
		if !exists {
			printed[position] = true
			fmt.Println(labels[position])
		}
	}
}

func main() {
	display([]string{"one"}, 2)
}
