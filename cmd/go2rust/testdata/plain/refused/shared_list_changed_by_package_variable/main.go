package main

import "fmt"

var kept []int

func show(list []int) {
	kept[0] = 9
	fmt.Println(list[0], len(list))
}

func main() {
	list := []int{1, 2, 3}
	part := list[:2]
	kept = part
	show(list)
	fmt.Println(list[0], part[0])
}
