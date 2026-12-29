package main

import (
	"fmt"
)

func main() {
	x := 0
outer:
	for i := 0; i < 5; i++ {
		for j := range 5 {
			if j == 3 {
				continue outer
			}
			if i == 3 {
				break outer
			}
			x += i * j
		}
	}
	for x < 100 {
		x *= 2
	}
	l := []int{1, 2, 3}
	for i := range l {
		l2 := l[i]
		l2++
		x += l2
	}
	fmt.Println(x)
}
