package main

import "fmt"

var list = []int{1, 2, 3}

func show(given []int) {
	list[0] = 9
	fmt.Println(given[0], len(given))
}

func main() {
	part := list[:2]
	show(list)
	fmt.Println(list[0], part[0])
}
