package main

import (
	"fmt"
)

func main() {
	n := -7
	var u uint8 = 200
	s := "né"
	fmt.Printf("[%5d|%-5d|%05d|%+d|%+05d|%3d|%v|%5v]\n", n, n, n, n+10, n+10, 12345, n, n)
	fmt.Printf("[%5s|%-5s|%s|%v|%7v|%-7v] 100%%\n", s, s, s, s, s, s)
	fmt.Printf("[%t|%6t|%-6t|%v] {%d} {}\n", n < 0, n > 0, true, false, u)
	fmt.Printf("a\tb\"c\\ %d\n\n", 5)
	fmt.Printf("no end")
	fmt.Println()
}
