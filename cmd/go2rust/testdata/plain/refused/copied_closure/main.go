package main

import (
	"fmt"
)

func show(name string, change func()) {
	change()
	fmt.Println(name)
}

func main() {
	name := "old"
	show(name, func() { name = "new" })
}
