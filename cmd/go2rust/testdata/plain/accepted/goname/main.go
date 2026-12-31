package main

import "fmt"

func go_div(a, b int) int { return a + b }

type Zero struct{ X int }

func main() {
	fmt.Println(go_div(1, 2), Zero{}.X)
}
