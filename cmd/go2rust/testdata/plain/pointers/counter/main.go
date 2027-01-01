package main

import "fmt"

type counter struct {
	name string
	n    int
}

func (c *counter) add(k int) { c.n += k }

func main() {
	c := counter{name: "apples"}
	c.add(2)
	c.add(3)
	fmt.Println(c.name, c.n)
}
