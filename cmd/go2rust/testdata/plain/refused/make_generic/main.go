package main

import "fmt"

func count[T any](n int) int {
	s := make([]T, n)
	return len(s)
}

func main() { fmt.Println(count[int](3)) }
