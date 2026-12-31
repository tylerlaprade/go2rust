package main

import (
	"fmt"
)

type person struct {
	name string
	age  int
}

func (p person) older() int {
	p.age++
	return p.age
}

func main() {
	p := person{"old", 1}
	fmt.Println(p.older(), p.age)
}
