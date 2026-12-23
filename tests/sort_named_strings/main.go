package main

import (
	"fmt"
	"slices"
)

type word string

func main() {
	words := []word{"b", "a"}
	slices.Sort(words)
	fmt.Println(words)
}
