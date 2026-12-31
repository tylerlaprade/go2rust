package main

import "fmt"

func at(i int) int {
	list := [3]int{4, 5, 6}
	if i > 0 {
		i = 3
		return list[i]
	}
	return list[2]
}

func main() {
	fmt.Println(at(0))
	fmt.Println(at(1))
}
