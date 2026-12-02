package main

import "fmt"

// A method of a defined function type called on a package-level variable
// of that type (#613).

type F func() int

func (f F) Twice() int { return f() + f() }

var g F = func() int { return 3 }

func main() {
	fmt.Println(g.Twice())
}
