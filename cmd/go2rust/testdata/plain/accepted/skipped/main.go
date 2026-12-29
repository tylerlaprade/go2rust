package main

import (
	"fmt"
)

func index() int { return 1 }
func main() {
	a := [1][2]int{}
	for i := range a[index()] {
		fmt.Println(i)
	}
}
