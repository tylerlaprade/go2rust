package main

import "fmt"

var ages = map[string]int{"ann": 30}

func show(name string, age int) { fmt.Println(name, age) }

func main() {
	for name, age := range ages {
		show(name, age)
	}
}
