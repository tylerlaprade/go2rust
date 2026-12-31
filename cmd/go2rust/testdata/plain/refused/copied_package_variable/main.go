package main

import (
	"fmt"
)

var current = "old"

func show(name string) {
	current = "new"
	fmt.Println(name)
}

func main() {
	show(current)
}
