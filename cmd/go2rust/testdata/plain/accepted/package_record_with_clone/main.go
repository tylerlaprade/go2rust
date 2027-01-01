package main

import "fmt"

type config struct{ name string }

func (c config) clone() config { return config{c.name + "!"} }

var base = config{"a"}

func main() {
	c := base
	c.name += "b"
	fmt.Println(c.name, base.name, c.clone().name)
}
