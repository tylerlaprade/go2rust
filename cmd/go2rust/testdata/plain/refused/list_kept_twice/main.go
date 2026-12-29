package main

import "fmt"

func main() {
	a := []int{1, 2}
	b := append(a, 3)
	b[0] = 9
	fmt.Println(a[0], b[0])
}
