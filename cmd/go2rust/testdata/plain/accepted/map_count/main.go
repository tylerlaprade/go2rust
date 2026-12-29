package main

import "fmt"

func main() {
	seen := map[string]int{}
	for _, w := range []string{"a", "b", "a"} {
		seen[w]++
	}
	fmt.Println(seen["a"], seen["b"], seen["c"], len(seen))
}
