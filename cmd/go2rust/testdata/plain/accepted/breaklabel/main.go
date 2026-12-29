package main

import (
	"fmt"
)

func main() {
L:
	for i := 0; i < 3; i++ {
		for j := 0; j < 2; j++ {
			if i == 1 {
				continue L
			}
			if i == 2 {
				break L
			}
			fmt.Println(i, j)
		}
	}
}
