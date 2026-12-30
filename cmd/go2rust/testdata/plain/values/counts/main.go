package main

import "fmt"

func main() {
	xs := []int{1, 2, 3, 4}
	n := len(xs)
	for i := 0; i < n; i++ {
		if i == 1 {
			continue
		}
		fmt.Println(xs[i])
	}
	for i := 1; i <= 3; i++ {
		fmt.Println(i - 2)
	}
	for i := 0; i < len(xs); i++ {
		if i == 0 {
			xs = append(xs, 5)
		}
		fmt.Println(xs[i])
	}
	for i := range xs {
		fmt.Println(xs[i])
	}
}
