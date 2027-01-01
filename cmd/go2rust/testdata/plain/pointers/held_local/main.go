package main

import "fmt"

type lamp struct {
	level int
	label string
}

type room struct{ light *lamp }

func main() {
	x := lamp{1, "desk"}
	p := &x
	kitchen := room{p}
	x.level = 5
	fmt.Println(p.level, kitchen.light.level)
	p.label = "hall"
	fmt.Println(x.label, kitchen.light.label)
	x = lamp{7, "new"}
	fmt.Println(p.level, p.label, kitchen.light == &x)
	kept := x
	p.level++
	fmt.Println(kept.level, x.level)
}
