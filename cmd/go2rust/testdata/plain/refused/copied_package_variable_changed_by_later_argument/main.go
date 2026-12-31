package main

import "fmt"

var current = "old"

func replace() string {
	current = "new"
	return "argument"
}

func show(name, other string) {
	fmt.Println(name, other)
}

func main() {
	show(current, replace())
}
