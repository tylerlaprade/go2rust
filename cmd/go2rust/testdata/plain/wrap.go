package main

import "fmt"

func twice(n int8) int8 { return n + n }

func main() {
	x := int8(100)
	fmt.Println(twice(x))
	n := 1
	for i := 0; i < 70; i++ {
		n = n * 3
	}
	fmt.Println(n)
}
