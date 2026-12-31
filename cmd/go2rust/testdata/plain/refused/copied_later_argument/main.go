package main

import (
	"fmt"
)

type person struct {
	name string
	age  int
}

func rename(p *person) int {
	p.name = "new"
	return 1
}

func show(name string, n int) {
	fmt.Println(name, n)
}

func main() {
	p := person{"old", 1}
	name := p.name
	show(name, rename(&p))
}
