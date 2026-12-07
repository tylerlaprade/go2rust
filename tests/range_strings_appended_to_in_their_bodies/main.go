package main

import (
	"fmt"
	"sort"
	"strings"
)

func label(s string, n int) string {
	s += strings.Repeat("!", n)
	return s
}

func main() {
	stock := map[string]int{"apple": 3, "pear": 0}
	var lines []string
	for name, n := range stock {
		name += ":"
		if n == 0 {
			name += " out"
		}
		lines = append(lines, name)
	}
	sort.Strings(lines)
	fmt.Println(lines)

	words := []string{"go", "rust"}
	for i, w := range words {
		w += fmt.Sprint(i)
		w += w
		fmt.Print(w, " ")
	}
	fmt.Println(words)

	for _, w := range [2]string{"x", "y"} {
		w += "z"
		fmt.Print(w)
	}
	fmt.Println()
	fmt.Println(label("hey", 2))
}
