package main

import "fmt"

func main() {
	var squares []int
	for i := 1; i <= 5; i++ {
		squares = append(squares, i*i)
	}
	sum := 0
	for _, s := range squares {
		sum += s
	}
	fmt.Println(len(squares), sum)
}
