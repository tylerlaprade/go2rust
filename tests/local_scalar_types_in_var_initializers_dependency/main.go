package main

import (
	"fmt"

	"example.com/varlocals/dep"
)

type Level float64

var local = func() string {
	type Level int
	var x any = Level(4)
	return fmt.Sprintf("%v %T", x, x)
}()

func main() {
	fmt.Println(dep.Boxed)
	fmt.Println(dep.Other)
	fmt.Println(dep.Flag(), local, Level(1.5))
}
