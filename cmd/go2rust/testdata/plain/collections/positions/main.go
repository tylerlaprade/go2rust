package main

import "fmt"

func Unique(items []string, size int) []int {
	seen := make(map[string]bool)
	positions := []int{}
	first := items[0]
	for i := 0; i < size; i++ {
		item := items[i]
		_, ok := seen[item]
		if !ok {
			seen[item] = true
			positions = append(positions, i)
		}
		if item != first {
			positions = append(positions, 0)
		}
	}
	return positions
}

func main() {
	items := []string{"red", "blue", "red"}
	for i, v := range Unique(items, len(items)) {
		fmt.Println(i, v)
	}
}
