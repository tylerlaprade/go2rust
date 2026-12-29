package main

import (
	"fmt"
)

func main() {
	x := 1
	for i := 0; i < 3; i++ {
		x, y := x+1, i
		fmt.Println(x, y)
		x, y = x+1, y+1
		fmt.Println(x, y)
	}
	fmt.Println(x)
}
