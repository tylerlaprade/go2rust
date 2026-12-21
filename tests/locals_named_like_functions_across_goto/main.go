package main

import "fmt"

func half(n int) int { return n / 2 }

func twice(n int) int { return n * 2 }

func steps(n int) int {
	count := 0
again:
	half := half(n)
	twice := uint8(twice(half))
	count += int(twice)
	n = half
	if n > 0 {
		goto again
	}
	return count
}

func main() {
	fmt.Println(steps(40))
	half := half(9)
	fmt.Println(half)
}
