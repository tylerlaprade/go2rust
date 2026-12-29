package main

import (
	"fmt"
)

func main() {
	a := [2]int{1, 2}
	for i, v := range a {
		a[1] = 9
		fmt.Println(i, v, a[1])
	}
}
