package main

import "fmt"

func show(list, other []int) {
	other[0] = 9
	fmt.Println(list[0], len(list))
}

func main() {
	list := []int{1, 2, 3}
	part := list[:2]
	show(list, part)
	fmt.Println(list[0], part[0])
}
