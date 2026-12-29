package main

import (
	"fmt"
)

func main() {
	x := 1
	{
		x, y := x+1, 3
		fmt.Println(x, y)
	}
	fmt.Println(x)
}
