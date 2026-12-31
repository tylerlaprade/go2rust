package main

import "fmt"

func total(list []int, start int) int {
	for _, n := range list {
		start += n
	}
	return start + len(list)
}

func size(m map[string]int) int { return len(m) + m["a"] }

func nothing() []int { return nil }

func main() {
	fmt.Println(total(nil, 4), total([]int{1, 2}, 3), size(nil), size(map[string]int{"a": 6}))
	fmt.Println(len(nothing()), total((nil), 1))
}
