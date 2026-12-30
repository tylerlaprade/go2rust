package main

import (
	"fmt"
	"math/rand"
)

func main() {
	for _, bound := range []int{1, 3, 16, 1<<40 + 37, 1<<62 + 3} {
		ok := true
		for i := 0; i < 128; i++ {
			n := rand.Intn(bound)
			if n < 0 || n >= bound {
				ok = false
			}
		}
		fmt.Println(bound, ok)
	}
	fmt.Println(rand.Intn(1))
}
