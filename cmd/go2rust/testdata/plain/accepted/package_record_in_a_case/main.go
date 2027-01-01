package main

import "fmt"

type person struct {
	name string
	age  int
}

var boss = person{"eve", 50}

func main() {
	p := person{"eve", 50}
	switch p {
	case boss:
		fmt.Println("boss")
	default:
		fmt.Println("other")
	}
}
