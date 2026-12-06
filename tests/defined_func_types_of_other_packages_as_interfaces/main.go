// A defined func type of another package is boxed into an interface by
// main: lib.Func as lib's own Stepper and as ops.Op, an interface of a
// package lib imports. Each call goes to the function the value holds.
package main

import (
	"fmt"

	"example.com/funcops/lib"
	"example.com/funcops/ops"
)

func main() {
	double := lib.Func(func(n int) int { return n * 2 })
	inc := lib.Func(func(n int) int { return n + 1 })
	fmt.Println(ops.Run(3, double, inc, double))
	var op ops.Op = inc
	fmt.Println(op.Name(), op.Apply(41))
	var s lib.Stepper = double
	fmt.Println(lib.Twice(s, 5), lib.Twice(inc, 0))
	list := []ops.Op{double, op}
	fmt.Println(ops.Run(1, list...))
}
