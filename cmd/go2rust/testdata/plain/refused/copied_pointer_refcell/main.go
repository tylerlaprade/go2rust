package main

import (
	"fmt"
)

type person struct {
	name string
	age  int
}

func show(p *person, name string) {
	p.name = "new"
	fmt.Println(name)
}

func main() {
	p := &person{"old", 1}
	q := p
	show(q, p.name)
}
