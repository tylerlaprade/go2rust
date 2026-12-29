package main

import "fmt"

func p(n int) int { fmt.Println("p", n); return n }

func main() {
	a := [2]int{1, 2}
	a[p(0)], a[p(1)] = a[p(1)], a[p(0)]
	fmt.Println(a[0], a[1])
}
