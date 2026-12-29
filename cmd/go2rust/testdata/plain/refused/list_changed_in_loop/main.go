package main

import "fmt"

func main() {
	a := []int{1, 2, 3}
	for i, x := range a {
		a[2] = 9
		fmt.Println(i, x)
	}
}
