package main

import (
	"fmt"

	"example.com/ifacenames/dep"
)

type label string

func (l label) Show() string { return string(l) }

func main() {
	var d dep.Display = dep.Box{N: 2}
	fmt.Println(dep.Render(d), dep.Render(label("hi")))
	var a dep.Any = dep.Wrap(5)
	fmt.Println(a)
}
