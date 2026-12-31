package main

import (
	"fmt"
)

type person struct {
	name string
	age  int
}

func main() {
	people := []person{{"ann", 1}, {"bob", 2}}
	best := people[1]
	people[1].name = "new"
	fmt.Println(best.name)
}
