package main

import (
	"fmt"
)

type person struct {
	name string
	age  int
}

func rename(p *person) string {
	p.name = "new"
	return "!"
}

func main() {
	p := person{"old", 1}
	name := p.name
	mark := rename(&p)
	fmt.Println(name + mark)
}
