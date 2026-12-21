package main

import "fmt"

// Builtins called with more operands than a function value of the
// runtime can take: max, min, append and print with fourteen and more.
func main() {
	fmt.Println(max(3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5, 8, 9, 7, 9), min(2.5, 7, 1.5, 8, 2, 8, 1, 8, 2, 8, 4, 5, 9, 0.5))
	s := append([]int(nil), 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16)
	fmt.Println(len(s), s[15])
	defer println(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20)
	print("a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "\n")
}
